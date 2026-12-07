------------------------- MODULE TestContainerCleanup ----------------------
(***************************************************************************)
(* Revalidate after a spec change: run `just tlc` (gate 4). It checks      *)
(* every formal/*.tla with a same-name .cfg; this log is                   *)
(* target/tlc/TestContainerCleanup.log. On a violation the trace is        *)
(* target/tlc/models/SpecTE.tla and SpecTE.cfg. The .cfg is complete: all  *)
(* constants, invariants, properties; fairness is in Spec.                 *)
(*                                                                         *)
(*   Operator                  Spec ids it encodes                         *)
(*   NeverRemoveInProgress     FR-004, US1.6, Edge "Two runs share"        *)
(*   OwnContainersGone         FR-001, FR-002, FR-005, US1.1-US1.4         *)
(*   WarningNamesLeftovers     FR-005, Clarification 3, Edge "engine       *)
(*                             unreachable"                                *)
(*   LeftoverRemoved           FR-003, FR-005, US1.5, Edge "killed run"    *)
(*   Kill, Land                US1.5, Assumptions (SIGKILL)                *)
(*   Interrupt                 FR-002, US1.4                               *)
(*   Observe, Remove, Finish   FR-003, FR-005                              *)
(*   JustfileClean (off)       FR-006, Clarification 2                     *)
(*                                                                         *)
(* Variants for a gap: copy the .cfg to a scratch dir, set one constant    *)
(* to FALSE (AnnounceFirst G1, DrainOnInterrupt G2, TracksOwn G3) or       *)
(* JustfileCleans to TRUE, and run TLC on it; each violates. Do not keep a *)
(* violating .cfg in formal/ (gate 4 fails on it).                         *)
(***************************************************************************)
(***************************************************************************)
(* 004 US1, FR-001 to FR-006 (with Clarifications 2 and 3 and the Edge     *)
(* Cases): test runs start, create database containers over time, and end  *)
(* normally, with a failing test, interrupted, or killed. At its end a run *)
(* removes its own containers and those of runs that ended without         *)
(* cleaning up, and never those of a run in progress. The engine can fail  *)
(* a cleanup: the run warns, its results stay, a later run removes the     *)
(* leftovers. The justfile removes nothing (FR-006).                       *)
(*                                                                         *)
(* The spec is silent on four mechanisms. The constants below select the   *)
(* spec-compatible choice (TRUE) or the permissive one (FALSE); the .cfg   *)
(* uses TRUE for all four, the FALSE runs are reported as gaps G1-G4.      *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets

CONSTANTS
    Runs,               \* test runs (the mutation tool runs 2 at a time, US1.6)
    KillRuns,           \* runs that may be killed (no cleanup, US1.5)
    MaxC,               \* containers one run creates at most
    MaxFail,            \* engine failures in total (FR-005)
    AnnounceFirst,      \* G1: a run is recognizable as in progress before its first container exists
    DrainOnInterrupt,   \* G2: an interrupted run cleans up only after its in-flight creations landed
    TracksOwn,          \* G3: a run knows its own containers even if listing fails (FR-005 names them)
    JustfileCleans      \* FR-006 negated: a justfile recipe removes all test containers

ASSUME Runs # {} /\ KillRuns \subseteq Runs /\ MaxC \in Nat \ {0} /\ MaxFail \in Nat
ASSUME {AnnounceFirst, DrainOnInterrupt, TracksOwn, JustfileCleans} \subseteq BOOLEAN

Phases == {"idle", "running", "cleaning", "done", "killed"}
Kinds == {"none", "normal", "interrupted"}
Results == {"none", "pass", "fail"}   \* the tests' result; the exit code mirrors it (FR-005)
AllC == Runs \X (1..MaxC)             \* a container: <<owner run, index>>

VARIABLES
    phase,       \* per run
    announced,   \* per run: others can tell it is in progress
    pend,        \* per run: creations sent to the engine, not yet landed
    made,        \* per run: indexes ever requested
    cont,        \* containers the engine holds
    observed,    \* per run: its cleanup has listed the containers
    todo,        \* per run: containers its cleanup still tries to remove
    failed,      \* per run: containers whose removal the engine failed
    warned,      \* per run: containers its warning names (FR-005)
    listFailed,  \* per run: the engine failed the listing
    kind,        \* per run: how it ended
    result,      \* per run: the tests' result
    exit,        \* per run: exit code (same domain as result)
    budget       \* engine failures left

vars == <<phase, announced, pend, made, cont, observed, todo, failed, warned,
          listFailed, kind, result, exit, budget>>

Owner(c) == c[1]
Alive(q) == phase[q] = "running" /\ announced[q]   \* what a cleanup can see of another run

TypeOK ==
    /\ phase \in [Runs -> Phases]
    /\ announced \in [Runs -> BOOLEAN]
    /\ pend \in [Runs -> SUBSET (1..MaxC)]
    /\ made \in [Runs -> SUBSET (1..MaxC)]
    /\ cont \subseteq AllC
    /\ observed \in [Runs -> BOOLEAN]
    /\ todo \in [Runs -> SUBSET AllC]
    /\ failed \in [Runs -> SUBSET AllC]
    /\ warned \in [Runs -> SUBSET AllC]
    /\ listFailed \in [Runs -> BOOLEAN]
    /\ kind \in [Runs -> Kinds]
    /\ result \in [Runs -> Results]
    /\ exit \in [Runs -> Results]
    /\ budget \in 0..MaxFail

Init ==
    /\ phase = [r \in Runs |-> "idle"]
    /\ announced = [r \in Runs |-> FALSE]
    /\ pend = [r \in Runs |-> {}]
    /\ made = [r \in Runs |-> {}]
    /\ cont = {}
    /\ observed = [r \in Runs |-> FALSE]
    /\ todo = [r \in Runs |-> {}]
    /\ failed = [r \in Runs |-> {}]
    /\ warned = [r \in Runs |-> {}]
    /\ listFailed = [r \in Runs |-> FALSE]
    /\ kind = [r \in Runs |-> "none"]
    /\ result = [r \in Runs |-> "none"]
    /\ exit = [r \in Runs |-> "none"]
    /\ budget = MaxFail

Start(r) ==
    /\ phase[r] = "idle"
    /\ phase' = [phase EXCEPT ![r] = "running"]
    /\ UNCHANGED <<announced, pend, made, cont, observed, todo, failed, warned,
                   listFailed, kind, result, exit, budget>>

Announce(r) ==
    /\ phase[r] = "running" /\ ~announced[r]
    /\ announced' = [announced EXCEPT ![r] = TRUE]
    /\ UNCHANGED <<phase, pend, made, cont, observed, todo, failed, warned,
                   listFailed, kind, result, exit, budget>>

\* A test of the run asks the engine for a container: it appears later (Land).
CreateReq(r) ==
    /\ phase[r] = "running"
    /\ AnnounceFirst => announced[r]
    /\ \E i \in (1..MaxC) \ made[r] :
        /\ made' = [made EXCEPT ![r] = @ \cup {i}]
        /\ pend' = [pend EXCEPT ![r] = @ \cup {i}]
    /\ UNCHANGED <<phase, announced, cont, observed, todo, failed, warned,
                   listFailed, kind, result, exit, budget>>

\* The engine finishes a creation; it also does so for a killed run (SIGKILL cannot recall it).
Land(r, i) ==
    /\ i \in pend[r]
    /\ pend' = [pend EXCEPT ![r] = @ \ {i}]
    /\ cont' = cont \cup {<<r, i>>}
    /\ UNCHANGED <<phase, announced, made, observed, todo, failed, warned,
                   listFailed, kind, result, exit, budget>>

\* All tests are done (passed, failed, or panicked): FR-001; cleanup starts.
EndTests(r, res) ==
    /\ phase[r] = "running" /\ pend[r] = {}
    /\ phase' = [phase EXCEPT ![r] = "cleaning"]
    /\ kind' = [kind EXCEPT ![r] = "normal"]
    /\ result' = [result EXCEPT ![r] = res]
    /\ exit' = [exit EXCEPT ![r] = res]
    /\ UNCHANGED <<announced, pend, made, cont, observed, todo, failed, warned,
                   listFailed, budget>>

\* Ctrl-C: cleanup runs before the run exits (FR-002). Tests may be mid-creation (G2).
Interrupt(r) ==
    /\ phase[r] = "running"
    /\ DrainOnInterrupt => pend[r] = {}
    /\ phase' = [phase EXCEPT ![r] = "cleaning"]
    /\ kind' = [kind EXCEPT ![r] = "interrupted"]
    /\ UNCHANGED <<announced, pend, made, cont, observed, todo, failed, warned,
                   listFailed, result, exit, budget>>

\* SIGKILL, also while the run cleans up: no more code of the run runs (US1.5).
Kill(r) ==
    /\ r \in KillRuns /\ phase[r] \in {"running", "cleaning"}
    /\ phase' = [phase EXCEPT ![r] = "killed"]
    /\ todo' = [todo EXCEPT ![r] = {}]
    /\ UNCHANGED <<announced, pend, made, cont, observed, failed, warned,
                   listFailed, kind, result, exit, budget>>

\* The cleanup lists the engine's containers once and keeps every one whose owner it does
\* not see as in progress (FR-003). The list can be stale later; the engine can fail it (FR-005).
Observe(r) ==
    /\ phase[r] = "cleaning" /\ ~observed[r]
    /\ \/ /\ todo' = [todo EXCEPT ![r] = {c \in cont : ~Alive(Owner(c))}]
          /\ UNCHANGED <<listFailed, budget>>
       \/ /\ budget > 0
          /\ budget' = budget - 1
          /\ listFailed' = [listFailed EXCEPT ![r] = TRUE]
          /\ todo' = [todo EXCEPT ![r] = IF TracksOwn
                                         THEN {c \in cont : Owner(c) = r} ELSE {}]
    /\ observed' = [observed EXCEPT ![r] = TRUE]
    /\ UNCHANGED <<phase, announced, pend, made, cont, failed, warned, kind, result, exit>>

\* Remove one container of the list, or the engine fails it (FR-005).
Remove(r, c) ==
    /\ phase[r] = "cleaning" /\ observed[r] /\ c \in todo[r]
    /\ todo' = [todo EXCEPT ![r] = @ \ {c}]
    /\ \/ /\ cont' = cont \ {c}
          /\ UNCHANGED <<failed, budget>>
       \/ /\ budget > 0 /\ c \in cont
          /\ budget' = budget - 1
          /\ failed' = [failed EXCEPT ![r] = @ \cup {c}]
          /\ UNCHANGED cont
    /\ UNCHANGED <<phase, announced, pend, made, observed, warned, listFailed, kind,
                   result, exit>>

\* The run exits; the warning names the failed removals; results and exit code stay (FR-005).
Finish(r) ==
    /\ phase[r] = "cleaning" /\ observed[r] /\ todo[r] = {}
    /\ phase' = [phase EXCEPT ![r] = "done"]
    /\ warned' = [warned EXCEPT ![r] = failed[r]]
    /\ UNCHANGED <<announced, pend, made, cont, observed, todo, failed, listFailed,
                   kind, result, exit, budget>>

\* FR-006 negated (off in the .cfg; with TRUE, NeverRemoveInProgress fails): a justfile recipe
\* that starts a run removes every test container.
JustfileClean ==
    /\ JustfileCleans /\ \E r \in Runs : phase[r] = "idle"
    /\ cont # {}
    /\ cont' = {}
    /\ UNCHANGED <<phase, announced, pend, made, observed, todo, failed, warned,
                   listFailed, kind, result, exit, budget>>

Finished == \A r \in Runs : phase[r] \in {"done", "killed"} /\ pend[r] = {}

Next ==
    \/ \E r \in Runs :
        \/ Start(r) \/ Announce(r) \/ CreateReq(r) \/ Interrupt(r) \/ Kill(r)
        \/ Observe(r) \/ Finish(r)
        \/ \E i \in 1..MaxC : Land(r, i)
        \/ \E res \in {"pass", "fail"} : EndTests(r, res)
        \/ \E c \in AllC : Remove(r, c)
    \/ JustfileClean
    \/ Finished /\ UNCHANGED vars      \* every run ended: not a deadlock

Fairness ==
    /\ \A r \in Runs :
        /\ WF_vars(Start(r)) /\ WF_vars(Announce(r)) /\ WF_vars(Observe(r))
        /\ WF_vars(Finish(r))
        /\ \A i \in 1..MaxC : WF_vars(Land(r, i))
        /\ \A res \in {"pass", "fail"} : WF_vars(EndTests(r, res))
        /\ \A c \in AllC : WF_vars(Remove(r, c))

Spec == Init /\ [][Next]_vars /\ Fairness

(***************************************************************************)
(* Properties                                                              *)
(***************************************************************************)

\* FR-004, US1.6: no cleanup removes a container of a run in progress.
NeverRemoveInProgress ==
    [][\A c \in cont \ cont' : phase[Owner(c)] # "running"]_vars

\* FR-001, FR-002, FR-005, US1.1-US1.4: a run that ended and exited (not killed) leaves no
\* container, unless the engine failed one of its removals or its listing.
OwnContainersGone ==
    \A r \in Runs : phase[r] = "done" =>
        \A c \in cont : Owner(c) = r => (c \in failed[r] \/ listFailed[r])

\* FR-005: the warning names every container the run left behind; results and exit code
\* are those of the tests; an interrupted run has no result.
WarningNamesLeftovers ==
    \A r \in Runs : phase[r] = "done" =>
        /\ \A c \in cont : Owner(c) = r => c \in warned[r]
        /\ exit[r] = result[r]
        /\ (kind[r] = "interrupted") = (result[r] = "none")

\* FR-003, FR-005: a leftover of a killed run or of a run whose cleanup failed is removed
\* if enough later runs (more than the failures left) start and end. Weak fairness on the
\* steps of a run; kills, interrupts, and engine failures are not forced.
LaterRuns == Cardinality({r \in Runs \ KillRuns : phase[r] = "idle"})
LeftoverRemoved ==
    \A c \in AllC :
        ((c \in cont /\ phase[Owner(c)] \in {"killed", "done"} /\ LaterRuns > budget)
            ~> c \notin cont)

=============================================================================
