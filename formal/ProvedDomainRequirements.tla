------------------------ MODULE ProvedDomainRequirements ------------------------
(***************************************************************************)
(* Requirements-level model of specs/002-proved-domain/spec.md, the domain *)
(* rules only: FR-001..FR-005 and User Stories 1 and 2 (scenarios US1.3-6, *)
(* US2.1-5) with the edge cases. The tooling requirements (FR-006..FR-019, *)
(* User Stories 3 and 4, SC-xxx) are not behaviors of the system under     *)
(* specification: see the report, they have no formula.                    *)
(*                                                                         *)
(* State: the tasks of ONE list (sequence of [pos, status, version]), the  *)
(* last reply System gave, and the last stored list System was asked to    *)
(* load. A step is one request, decided atomically (the database lock is   *)
(* a trusted assumption of the spec, not modeled).                         *)
(*                                                                         *)
(* acceptedFrom is a history variable: "History variables record           *)
(* information about the system's past behavior" (Lamport, Merz,           *)
(* "Auxiliary Variables in TLA+", arXiv:1703.05121). It only records the   *)
(* base of each accepted change, for the US1.6 check.                      *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    Limit,       \* FR-004/FR-005: 100 in the spec; small in the model
    MaxVersion,  \* FR-003: 2,147,483,647 in the spec; small in the model
    NA           \* sentinel: field not applicable

ASSUME Limit \in Nat \ {0}
ASSUME MaxVersion \in Nat \ {0}

InitVersion == 1  \* Key Entities "Task version": a new task starts at version 1
Statuses == {"open", "done"}  \* 001 FR-017, FR-020

VARIABLES tasks, reply, loadIn, loadOut, acceptedFrom
vars == <<tasks, reply, loadIn, loadOut, acceptedFrom>>

Versions == InitVersion..MaxVersion
Task == [pos : 1..Limit, status : Statuses, version : Versions]

NoReply == [kind |-> "none", i |-> NA, base |-> NA, status |-> NA,
            result |-> NA, task |-> NA]

\* Stored data candidates: a list of positions, up to one task too many,
\* positions from 0 to one too large (FR-005: missing, duplicate, zero,
\* out-of-order positions and "more than Limit" all occur).
Stored == UNION {[1..n -> 0..(Limit + 1)] : n \in 0..(Limit + 1)}

(***************************** Decisions **********************************)
\* FR-001: accepted if and only if the base equals the current version and
\* that version is below the maximum (FR-003); older or newer bases are rejected.
ChangeAccepted(t, base) == base = t.version /\ t.version < MaxVersion

\* FR-005: valid iff at most Limit tasks and positions exactly 1..n in order.
LoadValid(s) == Len(s) <= Limit /\ \A k \in 1..Len(s) : s[k] = k

(****************************** Behavior **********************************)
Init ==
    /\ tasks = <<>>
    /\ reply = NoReply
    /\ loadIn = <<>>
    /\ loadOut = "none"
    /\ acceptedFrom = <<>>

\* Key Entities "Task version": a new task starts open at version 1.
AddTask ==
    /\ UNCHANGED <<loadIn, loadOut, acceptedFrom>>
    /\ IF Len(tasks) < Limit
       THEN LET t == [pos |-> Len(tasks) + 1, status |-> "open",
                      version |-> InitVersion]
            IN /\ tasks' = Append(tasks, t)
               /\ reply' = [NoReply EXCEPT !.kind = "add",
                            !.result = "added", !.task = t]
       ELSE /\ tasks' = tasks
            /\ reply' = [NoReply EXCEPT !.kind = "add", !.result = "full"]

ChangeStatus ==
    /\ UNCHANGED <<loadIn, loadOut>>
    /\ \E i \in 1..Len(tasks), b \in Versions, s \in Statuses :
         IF ChangeAccepted(tasks[i], b)
         THEN LET t == [tasks[i] EXCEPT !.status = s,
                                        !.version = tasks[i].version + 1]
              IN /\ tasks' = [tasks EXCEPT ![i] = t]
                 /\ acceptedFrom' = Append(acceptedFrom, <<i, b>>)
                 /\ reply' = [kind |-> "change", i |-> i, base |-> b,
                              status |-> s, result |-> "accepted", task |-> t]
         ELSE /\ tasks' = tasks
              /\ acceptedFrom' = acceptedFrom
              /\ reply' = [kind |-> "change", i |-> i, base |-> b,
                           status |-> s, result |-> "rejected",
                           task |-> tasks[i]]

LoadStored ==
    /\ UNCHANGED <<tasks, acceptedFrom>>
    /\ reply' = NoReply  \* a load is not a reply to an add or a change
    /\ \E s \in Stored :
         /\ loadIn' = s
         /\ loadOut' = IF LoadValid(s) THEN "accepted" ELSE "rejected"

Next == AddTask \/ ChangeStatus \/ LoadStored

Spec == Init /\ [][Next]_vars

(**************************** Type invariant *******************************)
TypeInv ==
    /\ tasks \in Seq(Task)
    /\ reply \in [kind : {"none", "add", "change"},
                  i : (1..Limit) \cup {NA},
                  base : Versions \cup {NA},
                  status : Statuses \cup {NA},
                  result : {"added", "full", "accepted", "rejected", NA},
                  task : Task \cup {NA}]
    /\ loadIn \in Stored
    /\ loadOut \in {"none", "accepted", "rejected"}
    /\ acceptedFrom \in Seq((1..Limit) \X Versions)

(***************************** Invariants **********************************)
\* FR-004, FR-005, edge "99 tasks / 100 tasks", US2.1: at most Limit tasks,
\* positions are exactly 1..n (no gap), so every position is in 1..Limit.
ListShape ==
    /\ Len(tasks) <= Limit
    /\ \A k \in 1..Len(tasks) : tasks[k].pos = k

\* FR-005, US2.5: stored data with more than Limit tasks, or with positions
\* other than exactly 1..n in order, is never accepted when loaded.
LoadRejectsInvalid ==
    loadOut = "accepted" =>
        /\ Len(loadIn) <= Limit
        /\ \A k \in 1..Len(loadIn) : loadIn[k] = k

\* FR-005, US2.5: stored data with at most Limit tasks at positions exactly
\* 1..n in order is never rejected when loaded.
LoadAcceptsValid ==
    loadOut = "rejected" =>
        ~(Len(loadIn) <= Limit /\ \A k \in 1..Len(loadIn) : loadIn[k] = k)

\* US1.6: two changes from the same loaded version of a task are never both
\* stored (with AcceptWhenCurrent: the first below the maximum is stored).
OneAcceptPerBase ==
    \A x, y \in 1..Len(acceptedFrom) : x # y => acceptedFrom[x] # acceptedFrom[y]

(************************* Action properties *******************************)
IsChange(i) == reply'.kind = "change" /\ reply'.i = i

\* FR-001 (only if), US1.2/US1.3: accepted only when the base version equals
\* the task's current version (an older or newer base is rejected).
AcceptOnlyWhenCurrent ==
    [][\A i \in 1..Len(tasks) :
         (IsChange(i) /\ reply'.result = "accepted")
            => reply'.base = tasks[i].version]_vars

\* FR-001 (if), US1.4, US1.6, edge "same status": equal base below maximum is
\* accepted, for every requested status, including the one the task has.
AcceptWhenCurrent ==
    [][\A i \in 1..Len(tasks) :
         (IsChange(i) /\ reply'.base = tasks[i].version
                      /\ tasks[i].version < MaxVersion)
            => reply'.result = "accepted"]_vars

\* FR-002, US1.4: accepted change stores the requested status, advances the
\* version by exactly one, changes nothing else, and returns the stored task.
AcceptedStoresAndAdvances ==
    [][\A i \in 1..Len(tasks) :
         (IsChange(i) /\ reply'.result = "accepted")
            => /\ tasks' = [tasks EXCEPT ![i] =
                    [tasks[i] EXCEPT !.status = reply'.status,
                                     !.version = tasks[i].version + 1]]
               /\ reply'.task = tasks'[i]]_vars

\* FR-002, US1.3: rejected change leaves the task unchanged and returns
\* the current task.
RejectedLeavesUnchanged ==
    [][\A i \in 1..Len(tasks) :
         (IsChange(i) /\ reply'.result = "rejected")
            => /\ tasks' = tasks
               /\ reply'.task = tasks[i]]_vars

\* FR-003, US1.5, edge "never wraps": at maximum version every change is
\* rejected, whatever base and status it carries.
MaxVersionRejects ==
    [][\A i \in 1..Len(tasks) :
         (IsChange(i) /\ tasks[i].version = MaxVersion)
            => reply'.result = "rejected"]_vars

\* US2.3, edge "never wraps": a version stays or goes up by one; it never
\* decreases.
VersionOnlyAdvancesByOne ==
    [][\A i \in 1..Len(tasks) :
         tasks'[i].version \in {tasks[i].version, tasks[i].version + 1}]_vars

\* FR-004, US2.1: a new task takes position count + 1, in 1..Limit.
AddTakesNextPosition ==
    [][reply'.kind = "add" /\ reply'.result = "added"
        => /\ reply'.task.pos = Len(tasks) + 1
           /\ reply'.task.pos \in 1..Limit
           /\ tasks' = Append(tasks, reply'.task)]_vars

\* FR-005, US2.2, edge "100 tasks": add only below Limit; at Limit no
\* task is added and the list is reported full.
AddOnlyBelowLimit ==
    [][reply'.kind = "add"
        => IF Len(tasks) < Limit
           THEN reply'.result = "added"
           ELSE /\ reply'.result = "full" /\ tasks' = tasks]_vars

=============================================================================
