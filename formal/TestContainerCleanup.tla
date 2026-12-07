------------------------- MODULE TestContainerCleanup ----------------------
(***************************************************************************)
(* Domain model: test-container cleanup (004 US1, FR-001 to FR-005, plan   *)
(* research R3 and R4). Test processes start, create database containers,  *)
(* and end normally, interrupted, or killed. At its end a process removes  *)
(* its own containers and those of processes that ended without cleaning   *)
(* up, never those of a process in progress. The engine can fail a         *)
(* cleanup; a later process removes the leftovers. Only interleavings are  *)
(* modeled: results, exit code, and warning text are unit-tested (FR-005), *)
(* and FR-006 (justfile removes nothing) is checked by SC-001.             *)
(*                                                                         *)
(* Revalidate after a behavioral spec change: edit this .tla (what a rule  *)
(* means) or the .cfg (a number or a design setting), then `just tlc`.     *)
(* Spec: specs/004-rust-test-hardening/spec.md; plan: research.md there.   *)
(* "Clar. G1" is the Clarifications bullet ending "TLA+ gap G1".           *)
(*                                                                         *)
(*   Operator                  Spec ids it encodes                         *)
(*   NeverRemoveInProgress     FR-004, US1.6, Clar. G1, Key Entities "Test *)
(*                             run", Edge "Two runs share"                 *)
(*   OwnContainersGone         FR-001, FR-002, FR-005, US1.1-US1.4,        *)
(*                             Clar. G2, Clar. G3                          *)
(*   NextRunRemovesKilled      FR-003, US1.5                               *)
(*   LeftoverRemoved           FR-003, FR-005, US1.5, Edge "killed run",   *)
(*                             Edge "engine unreachable"                   *)
(*   Start, CreateReq, Land    US1.1-US1.4                                 *)
(*   EndTests                  FR-001, US1.1-US1.3 (pass, fail, or panic)  *)
(*   Interrupt, Drain          FR-002, US1.4, Clar. G2                     *)
(*   Kill                      US1.5, Assumptions (SIGKILL)                *)
(*   InProgress, Alive,        FR-004, Clar. G1, Key Entities "Test run",  *)
(*   CreateFile, LockFile,     plan R3 (lock file)                         *)
(*   CheckFile                                                             *)
(*   Recorded                  FR-005, Clar. G3, Key Entities "Test        *)
(*                             container", plan R4 (names and IDs)         *)
(*   Observe, Remove           FR-003, FR-005, Edge "engine unreachable"   *)
(*   Finish                    FR-001, FR-002, FR-005                      *)
(*   TypeOK, Finished,         helpers: no spec id                         *)
(*   Fairness, LaterRuns                                                   *)
(*                                                                         *)
(* Not modeled: Edge "a test that starts its own database" needs two       *)
(* containers per process (MaxC = 2), which takes TLC over 10 minutes;     *)
(* test edge_isolated_database_removed covers it (data-model.md).          *)
(*                                                                         *)
(* Each design constant is TRUE in the .cfg; FALSE is the alternative the  *)
(* spec or plan rejected. TestContainerCleanup_G1/G2/G3/R3.cfg each set    *)
(* one to FALSE, and `just tlc` expects the violation on their first line. *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets

CONSTANTS
    Runs,               \* test processes (nextest runs several at once, US1.6)
    KillRuns,           \* processes that may be killed (no cleanup, US1.5)
    MaxC,               \* containers one process creates at most
    MaxFail,            \* engine failures in total (FR-005)
    AnnounceFirst,      \* G1: the in-progress mark exists before the first container
    DrainOnInterrupt,   \* G2: on Ctrl-C, cleanup waits for creations in progress
    TracksOwn,          \* G3: a failed listing falls back to the recorded names
    VerifyLockFile      \* R3: after flock, check the lock file is still on its path

ASSUME Runs # {} /\ KillRuns \subseteq Runs /\ MaxC \in Nat \ {0} /\ MaxFail \in Nat
ASSUME {AnnounceFirst, DrainOnInterrupt, TracksOwn, VerifyLockFile} \subseteq BOOLEAN

Phases == {"idle", "running", "draining", "cleaning", "done", "killed"}
Marks == {"none", "file", "locked", "ok"}
AllC == Runs \X (1..MaxC)             \* a container: <<owner, index>>

VARIABLES
    phase,       \* per process
    mark,        \* per process: its lock-file steps
    onPath,      \* per process: its lock file is on its path (a cleanup can delete it)
    pend,        \* per process: creations sent to the engine, not yet landed
    made,        \* per process: indexes requested (names recorded before creation)
    cont,        \* containers the engine holds
    observed,    \* per process: its cleanup has listed
    todo,        \* per process: containers its cleanup still tries to remove
    failed,      \* per process: containers whose removal the engine failed
    listFailed,  \* per process: the engine failed its listing
    budget,      \* engine failures left
    listedKilled \* per process: killed processes' containers that existed at its listing

vars == <<phase, mark, onPath, pend, made, cont, observed, todo, failed, listFailed,
          budget, listedKilled>>

Owner(c) == c[1]
\* In progress until the process exits: it runs tests, drains, or cleans up.
InProgress(q) == phase[q] \in {"running", "draining", "cleaning"}
\* What a cleanup sees of another process: a lock file on its path that it cannot lock.
\* The kernel drops the lock when the process exits, also by SIGKILL.
Alive(q) == InProgress(q) /\ onPath[q] /\ mark[q] \in {"locked", "ok"}
\* The names the process recorded, each before asking the engine (R4).
Recorded(r) == {<<r, i>> : i \in made[r]}

TypeOK ==
    /\ phase \in [Runs -> Phases]
    /\ mark \in [Runs -> Marks]
    /\ onPath \in [Runs -> BOOLEAN]
    /\ pend \in [Runs -> SUBSET (1..MaxC)]
    /\ made \in [Runs -> SUBSET (1..MaxC)]
    /\ cont \subseteq AllC
    /\ observed \in [Runs -> BOOLEAN]
    /\ todo \in [Runs -> SUBSET AllC]
    /\ failed \in [Runs -> SUBSET AllC]
    /\ listFailed \in [Runs -> BOOLEAN]
    /\ budget \in 0..MaxFail
    /\ listedKilled \in [Runs -> SUBSET AllC]

Init ==
    /\ phase = [r \in Runs |-> "idle"]
    /\ mark = [r \in Runs |-> "none"]
    /\ onPath = [r \in Runs |-> FALSE]
    /\ pend = [r \in Runs |-> {}]
    /\ made = [r \in Runs |-> {}]
    /\ cont = {}
    /\ observed = [r \in Runs |-> FALSE]
    /\ todo = [r \in Runs |-> {}]
    /\ failed = [r \in Runs |-> {}]
    /\ listFailed = [r \in Runs |-> FALSE]
    /\ budget = MaxFail
    /\ listedKilled = [r \in Runs |-> {}]

Start(r) ==
    /\ phase[r] = "idle"
    /\ phase' = [phase EXCEPT ![r] = "running"]
    /\ UNCHANGED <<mark, onPath, pend, made, cont, observed, todo, failed, listFailed,
                   budget, listedKilled>>

\* R3, the in-progress mark: create a lock file under a fresh token, lock it, check that the
\* path still holds it. A cleanup can delete the file between these steps.
CreateFile(r) ==
    /\ phase[r] = "running" /\ mark[r] = "none"
    /\ mark' = [mark EXCEPT ![r] = "file"]
    /\ onPath' = [onPath EXCEPT ![r] = TRUE]
    /\ UNCHANGED <<phase, pend, made, cont, observed, todo, failed, listFailed, budget,
                   listedKilled>>

\* flock also succeeds on a file a cleanup deleted (the cleanup released its lock).
LockFile(r) ==
    /\ phase[r] = "running" /\ mark[r] = "file"
    /\ mark' = [mark EXCEPT ![r] = "locked"]
    /\ UNCHANGED <<phase, onPath, pend, made, cont, observed, todo, failed, listFailed,
                   budget, listedKilled>>

\* With VerifyLockFile, a file gone from its path means: start again with a new token.
CheckFile(r) ==
    /\ phase[r] = "running" /\ mark[r] = "locked"
    /\ mark' = [mark EXCEPT ![r] = IF onPath[r] \/ ~VerifyLockFile THEN "ok" ELSE "none"]
    /\ UNCHANGED <<phase, onPath, pend, made, cont, observed, todo, failed, listFailed,
                   budget, listedKilled>>

\* A test asks the engine for a container; it appears later (Land).
CreateReq(r) ==
    /\ phase[r] = "running"
    /\ AnnounceFirst => mark[r] = "ok"
    /\ \E i \in (1..MaxC) \ made[r] :
        /\ made' = [made EXCEPT ![r] = @ \cup {i}]
        /\ pend' = [pend EXCEPT ![r] = @ \cup {i}]
    /\ UNCHANGED <<phase, mark, onPath, cont, observed, todo, failed, listFailed, budget,
                   listedKilled>>

\* The engine finishes a creation, also for a killed process.
Land(r, i) ==
    /\ i \in pend[r]
    /\ pend' = [pend EXCEPT ![r] = @ \ {i}]
    /\ cont' = cont \cup {<<r, i>>}
    /\ UNCHANGED <<phase, mark, onPath, made, observed, todo, failed, listFailed, budget,
                   listedKilled>>

\* All tests are done (passed, failed, or panicked): cleanup starts (FR-001).
EndTests(r) ==
    /\ phase[r] = "running" /\ pend[r] = {}
    /\ phase' = [phase EXCEPT ![r] = "cleaning"]
    /\ UNCHANGED <<mark, onPath, pend, made, cont, observed, todo, failed, listFailed,
                   budget, listedKilled>>

\* Ctrl-C (FR-002): no new creation; with G2, cleanup waits for those in progress (Drain).
Interrupt(r) ==
    /\ phase[r] = "running"
    /\ phase' = [phase EXCEPT ![r] = IF DrainOnInterrupt THEN "draining" ELSE "cleaning"]
    /\ UNCHANGED <<mark, onPath, pend, made, cont, observed, todo, failed, listFailed,
                   budget, listedKilled>>

Drain(r) ==
    /\ phase[r] = "draining" /\ pend[r] = {}
    /\ phase' = [phase EXCEPT ![r] = "cleaning"]
    /\ UNCHANGED <<mark, onPath, pend, made, cont, observed, todo, failed, listFailed,
                   budget, listedKilled>>

\* SIGKILL, also during cleanup: no more code of the process runs (US1.5).
Kill(r) ==
    /\ r \in KillRuns /\ InProgress(r)
    /\ phase' = [phase EXCEPT ![r] = "killed"]
    /\ todo' = [todo EXCEPT ![r] = {}]
    /\ UNCHANGED <<mark, onPath, pend, made, cont, observed, failed, listFailed, budget,
                   listedKilled>>

\* The cleanup lists once: its own containers and those whose owner is not Alive (FR-003,
\* G1); it deletes the lock files it can lock (R3). The list can be stale later. If the
\* engine fails the listing (FR-005): with G3, the recorded names.
Observe(r) ==
    /\ phase[r] = "cleaning" /\ ~observed[r]
    /\ \/ /\ todo' = [todo EXCEPT ![r] = {c \in cont : Owner(c) = r \/ ~Alive(Owner(c))}]
          /\ onPath' = [q \in Runs |-> onPath[q] /\ (q = r \/ Alive(q))]
          /\ UNCHANGED <<listFailed, budget>>
       \/ /\ budget > 0
          /\ budget' = budget - 1
          /\ listFailed' = [listFailed EXCEPT ![r] = TRUE]
          /\ todo' = [todo EXCEPT ![r] = IF TracksOwn THEN Recorded(r) ELSE {}]
          /\ UNCHANGED onPath
    /\ listedKilled' = [listedKilled EXCEPT ![r] = {c \in cont : phase[Owner(c)] = "killed"}]
    /\ observed' = [observed EXCEPT ![r] = TRUE]
    /\ UNCHANGED <<phase, mark, pend, made, cont, failed>>

\* Remove one listed container (a name the engine does not know counts as removed), or the
\* engine fails it (FR-005).
Remove(r, c) ==
    /\ phase[r] = "cleaning" /\ observed[r] /\ c \in todo[r]
    /\ todo' = [todo EXCEPT ![r] = @ \ {c}]
    /\ \/ /\ cont' = cont \ {c}
          /\ UNCHANGED <<failed, budget>>
       \/ /\ budget > 0 /\ c \in cont
          /\ budget' = budget - 1
          /\ failed' = [failed EXCEPT ![r] = @ \cup {c}]
          /\ UNCHANGED cont
    /\ UNCHANGED <<phase, mark, onPath, pend, made, observed, listFailed, listedKilled>>

\* The process deletes its lock file and exits; the warning names `failed` (FR-005).
Finish(r) ==
    /\ phase[r] = "cleaning" /\ observed[r] /\ todo[r] = {}
    /\ phase' = [phase EXCEPT ![r] = "done"]
    /\ onPath' = [onPath EXCEPT ![r] = FALSE]
    /\ UNCHANGED <<mark, pend, made, cont, observed, todo, failed, listFailed, budget,
                   listedKilled>>

Finished == \A r \in Runs : phase[r] \in {"done", "killed"} /\ pend[r] = {}

Next ==
    \/ \E r \in Runs :
        \/ Start(r) \/ CreateFile(r) \/ LockFile(r) \/ CheckFile(r) \/ CreateReq(r)
        \/ EndTests(r) \/ Interrupt(r) \/ Drain(r) \/ Kill(r) \/ Observe(r) \/ Finish(r)
        \/ \E i \in 1..MaxC : Land(r, i)
        \/ \E c \in AllC : Remove(r, c)
    \/ Finished /\ UNCHANGED vars      \* every process ended: not a deadlock

Fairness ==
    \A r \in Runs :
        /\ WF_vars(Start(r)) /\ WF_vars(CreateFile(r)) /\ WF_vars(LockFile(r))
        /\ WF_vars(CheckFile(r)) /\ WF_vars(EndTests(r)) /\ WF_vars(Drain(r))
        /\ WF_vars(Observe(r)) /\ WF_vars(Finish(r))
        /\ \A i \in 1..MaxC : WF_vars(Land(r, i))
        /\ \A c \in AllC : WF_vars(Remove(r, c))

Spec == Init /\ [][Next]_vars /\ Fairness

(***************************************************************************)
(* Properties                                                              *)
(***************************************************************************)

\* FR-004, US1.6, G1: a container of a process in progress is removed only by that
\* process's own cleanup (its Remove step takes it off its own list).
NeverRemoveInProgress ==
    [][\A c \in cont \ cont' : InProgress(Owner(c))
        => (c \in todo[Owner(c)] /\ c \notin todo'[Owner(c)])]_vars

\* FR-001, FR-002, FR-005, G2, G3: a process that exited (not killed) leaves no container,
\* unless the engine failed its removal; a failed listing is no excuse.
OwnContainersGone ==
    \A r \in Runs : phase[r] = "done" =>
        \A c \in cont : Owner(c) = r => c \in failed[r]

\* FR-003, US1.5: a process whose listing worked has removed every container of a killed
\* process that existed when it listed, unless the engine failed that removal.
NextRunRemovesKilled ==
    \A r \in Runs : (phase[r] = "done" /\ ~listFailed[r]) =>
        \A c \in listedKilled[r] : c \notin cont \/ c \in failed[r]

\* FR-003, FR-005: a leftover is removed if more later processes start and end than engine
\* failures are left. Kills, interrupts, and engine failures are not forced.
LaterRuns == Cardinality({r \in Runs \ KillRuns : phase[r] = "idle"})
LeftoverRemoved ==
    \A c \in AllC :
        ((c \in cont /\ phase[Owner(c)] \in {"killed", "done"} /\ LaterRuns > budget)
            ~> c \notin cont)

=============================================================================
