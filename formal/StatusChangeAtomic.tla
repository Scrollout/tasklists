------------------------- MODULE StatusChangeAtomic -------------------------
(***************************************************************************)
(* The status change as one atomic step: the abstract spec that            *)
(* StatusChange.tla must implement (002 research R3: "the locked           *)
(* transaction implements" an atomic check-and-set).                       *)
(*                                                                         *)
(* Mark is Tasklists.tla's Mark for one task, plus 002 FR-003: at the      *)
(* maximum version every change is rejected (Tasklists.tla instead         *)
(* disables Mark at the maximum).                                          *)
(***************************************************************************)
EXTENDS Naturals

CONSTANTS
    Clients,     \* browsers acting at the same time
    MaxVersion   \* SPEC_MAX_VERSION, small to keep the state space finite

ASSUME MaxVersion \in Nat \ {0}

Statuses == {"open", "done"}

VARIABLES
    version,  \* the task's stored version
    status,   \* the task's stored status
    seen      \* [Clients -> 1..MaxVersion] version each client last loaded (its If-Match)

vars == <<version, status, seen>>

TypeOK ==
    /\ version \in 1..MaxVersion
    /\ status \in Statuses
    /\ seen \in [Clients -> 1..MaxVersion]

Init ==
    /\ version = 1
    /\ status = "open"
    /\ seen = [c \in Clients |-> 1]

\* PUT .../status with If-Match: seen[c]. Accept only from the current version
\* below the maximum (002 FR-001, FR-002, FR-003); else 412 with the current task.
Mark(c, s) ==
    IF seen[c] = version /\ version < MaxVersion
       THEN /\ status' = s
            /\ version' = version + 1
            /\ seen' = [seen EXCEPT ![c] = version + 1]
       ELSE /\ seen' = [seen EXCEPT ![c] = version]
            /\ UNCHANGED <<status, version>>

\* GET: the client loads the current version.
Reload(c) ==
    /\ seen' = [seen EXCEPT ![c] = version]
    /\ UNCHANGED <<status, version>>

Next == \E c \in Clients : Reload(c) \/ \E s \in Statuses : Mark(c, s)

Spec == Init /\ [][Next]_vars

=============================================================================
