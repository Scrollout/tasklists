---------------------------- MODULE StatusChange ----------------------------
(***************************************************************************)
(* 002-proved-domain: a status change as storage runs it (research R3,     *)
(* FR-006, pg_task_list_repository.rs set_task_status):                    *)
(*   1. LockRead: SELECT ... FOR UPDATE on the task row, read it           *)
(*      (lock_task_for_status.sql)                                         *)
(*   2. Decide: the proved rule Task::change_status (rule PR-1)            *)
(*   3. WriteCommit: UPDATE without a version check, then commit           *)
(*      (update_task_status.sql), or RejectRollback: return the task as    *)
(*      read (412) and roll back                                           *)
(*                                                                         *)
(* Checks that these steps keep I7 and I8 of Tasklists.tla, keep FR-003,   *)
(* and implement the atomic check-and-set of StatusChangeAtomic.tla.       *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets

CONSTANTS
    Clients,     \* browsers acting at the same time
    MaxVersion,  \* SPEC_MAX_VERSION, small to keep the state space finite
    NoClient     \* model value: "no lock holder"

ASSUME
    /\ MaxVersion \in Nat \ {0}
    /\ NoClient \notin Clients

Statuses == {"open", "done"}
Steps == {"idle", "read", "accepted", "rejected"}

VARIABLES
    version,      \* the task's stored version
    status,       \* the task's stored status
    lock,         \* holder of the task row lock
    pc,           \* [Clients -> Steps] where each client's request is
    expected,     \* [Clients -> 1..MaxVersion] If-Match of the request in flight
    want,         \* [Clients -> Statuses] status the request asks for
    readVersion,  \* [Clients -> 1..MaxVersion] version read under the lock
    seen,         \* [Clients -> 1..MaxVersion] version each client last loaded
    appliedFrom,  \* SUBSET (1..MaxVersion) versions accepted changes were based on
    updates       \* number of accepted changes

vars == <<version, status, lock, pc, expected, want, readVersion, seen, appliedFrom, updates>>

TypeOK ==
    /\ version \in 1..MaxVersion
    /\ status \in Statuses
    /\ lock \in Clients \cup {NoClient}
    /\ pc \in [Clients -> Steps]
    /\ expected \in [Clients -> 1..MaxVersion]
    /\ want \in [Clients -> Statuses]
    /\ readVersion \in [Clients -> 1..MaxVersion]
    /\ seen \in [Clients -> 1..MaxVersion]
    /\ appliedFrom \subseteq 1..MaxVersion
    /\ updates \in Nat

Init ==
    /\ version = 1
    /\ status = "open"
    /\ lock = NoClient
    /\ pc = [c \in Clients |-> "idle"]
    /\ expected = [c \in Clients |-> 1]
    /\ want = [c \in Clients |-> "open"]
    /\ readVersion = [c \in Clients |-> 1]
    /\ seen = [c \in Clients |-> 1]
    /\ appliedFrom = {}
    /\ updates = 0

Release == lock' = NoClient

\* Step 1: PUT .../status with If-Match: seen[c]. Wait until the lock is free.
LockRead(c, s) ==
    /\ pc[c] = "idle"
    /\ lock = NoClient
    /\ lock' = c
    /\ expected' = [expected EXCEPT ![c] = seen[c]]
    /\ want' = [want EXCEPT ![c] = s]
    /\ readVersion' = [readVersion EXCEPT ![c] = version]
    /\ pc' = [pc EXCEPT ![c] = "read"]
    /\ UNCHANGED <<version, status, seen, appliedFrom, updates>>

\* Step 2: Task::change_status on the task as read (rule PR-1).
Decide(c) ==
    /\ pc[c] = "read"
    /\ pc' = [pc EXCEPT ![c] =
                IF expected[c] = readVersion[c] /\ readVersion[c] < MaxVersion
                   THEN "accepted" ELSE "rejected"]
    /\ UNCHANGED <<version, status, lock, expected, want, readVersion, seen, appliedFrom, updates>>

\* Step 3a: UPDATE with the decided status and version, commit, release the lock.
WriteCommit(c) ==
    /\ pc[c] = "accepted"
    /\ version' = readVersion[c] + 1
    /\ status' = want[c]
    /\ seen' = [seen EXCEPT ![c] = readVersion[c] + 1]
    /\ appliedFrom' = appliedFrom \cup {expected[c]}
    /\ updates' = updates + 1
    /\ Release
    /\ pc' = [pc EXCEPT ![c] = "idle"]
    /\ UNCHANGED <<expected, want, readVersion>>

\* Step 3b: 412 with the task as read, roll back, release the lock.
RejectRollback(c) ==
    /\ pc[c] = "rejected"
    /\ seen' = [seen EXCEPT ![c] = readVersion[c]]
    /\ Release
    /\ pc' = [pc EXCEPT ![c] = "idle"]
    /\ UNCHANGED <<version, status, expected, want, readVersion, appliedFrom, updates>>

\* GET: a client with no request in flight loads the current version.
Reload(c) ==
    /\ pc[c] = "idle"
    /\ seen' = [seen EXCEPT ![c] = version]
    /\ UNCHANGED <<version, status, lock, pc, expected, want, readVersion, appliedFrom, updates>>

Next ==
    \E c \in Clients :
        \/ \E s \in Statuses : LockRead(c, s)
        \/ Decide(c)
        \/ WriteCommit(c)
        \/ RejectRollback(c)
        \/ Reload(c)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Invariants, as in Tasklists.tla for one task.                           *)

\* I7: no two accepted changes were based on the same version: no lost update (001 FR-018)
NoLostUpdate == Cardinality(appliedFrom) = updates

\* I8: the version is 1 plus the accepted changes; clients never see a future version
VersionMatchesHistory ==
    /\ version = 1 + updates
    /\ \A c \in Clients : seen[c] <= version

(* Properties.                                                             *)

\* 002 FR-003: a task at the maximum version never changes.
MaxVersionFrozen ==
    [][version = MaxVersion => (version' = version /\ status' = status)]_<<version, status>>

\* 002 research R3: every behavior is a behavior of the atomic check-and-set.
Atomic == INSTANCE StatusChangeAtomic
ImplementsAtomic == Atomic!Spec

=============================================================================
