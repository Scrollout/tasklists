----------------------------- MODULE Tasklists -----------------------------
(***************************************************************************)
(* Tasklists Tracer (feature 001): safety of concurrent task adds near     *)
(* the per-list task limit, duplicate submissions, and stale status        *)
(* changes.                                                                *)
(*                                                                         *)
(* Design under check (see ../research.md R2, R3, R4):                     *)
(*   - Adding a task locks the list row, reads task_count, and inserts at   *)
(*     position task_count + 1. A rejected or failed add rolls back.        *)
(*   - Each add carries an idempotency key; the key row is inserted first,  *)
(*     so a second delivery of the same key waits and cannot add again.     *)
(*   - A status change is a compare-and-set on the task version the client  *)
(*     last saw; a stale version is rejected and the client sees the        *)
(*     current version.                                                     *)
(*                                                                         *)
(* A created task is identified by the idempotency key that created it.    *)
(* Traceability of each invariant: ../data-model.md, section Invariants.   *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Lists,       \* list IDs that may be created
    Clients,     \* browsers acting at the same time
    Keys,        \* add-task submissions (idempotency keys)
    MaxTasks,    \* task limit per list (100 in production)
    MaxVersion,  \* bound on task versions; keeps the state space finite
    NoList,      \* model value: "no list"
    NoKey        \* model value: "no lock holder"

ASSUME
    /\ MaxTasks \in Nat \ {0}
    /\ MaxVersion \in Nat \ {0}
    /\ NoList \notin Lists
    /\ NoKey \notin Keys

Statuses == {"open", "done"}
KeyStates == {"new", "inflight", "created"}

VARIABLES
    exists,       \* [Lists -> BOOLEAN]                 list row exists
    count,        \* [Lists -> 0..MaxTasks]             task_count column
    lock,         \* [Lists -> Keys \cup {NoKey}]       holder of the list row lock
    keyState,     \* [Keys -> KeyStates]                idempotency key state
    keyList,      \* [Keys -> Lists \cup {NoList}]      list targeted by an in-flight add
    snap,         \* [Keys -> 0..MaxTasks]              task_count read under the lock
    taskList,     \* [Keys -> Lists \cup {NoList}]      list of the task created by the key
    pos,          \* [Keys -> 0..MaxTasks]              task position (0 = no task)
    status,       \* [Keys -> Statuses]                 task status
    version,      \* [Keys -> 0..MaxVersion]            task version (0 = no task)
    seen,         \* [Clients -> [Keys -> 0..MaxVersion]] version each client last loaded
    appliedFrom,  \* [Keys -> SUBSET (1..MaxVersion)]   versions clients based accepted changes on
    updates       \* [Keys -> 0..MaxVersion]            number of accepted status changes

vars == <<exists, count, lock, keyState, keyList, snap, taskList, pos, status,
          version, seen, appliedFrom, updates>>

taskVars == <<taskList, pos, status, version>>
historyVars == <<appliedFrom, updates>>

-----------------------------------------------------------------------------

Init ==
    /\ exists = [l \in Lists |-> FALSE]
    /\ count = [l \in Lists |-> 0]
    /\ lock = [l \in Lists |-> NoKey]
    /\ keyState = [k \in Keys |-> "new"]
    /\ keyList = [k \in Keys |-> NoList]
    /\ snap = [k \in Keys |-> 0]
    /\ taskList = [k \in Keys |-> NoList]
    /\ pos = [k \in Keys |-> 0]
    /\ status = [k \in Keys |-> "open"]
    /\ version = [k \in Keys |-> 0]
    /\ seen = [c \in Clients |-> [k \in Keys |-> 0]]
    /\ appliedFrom = [k \in Keys |-> {}]
    /\ updates = [k \in Keys |-> 0]

\* POST /lists (FR-001). Creation idempotency uses the same key mechanism as AddBegin.
CreateList(l) ==
    /\ ~exists[l]
    /\ exists' = [exists EXCEPT ![l] = TRUE]
    /\ UNCHANGED <<count, lock, keyState, keyList, snap, seen>>
    /\ UNCHANGED taskVars
    /\ UNCHANGED historyVars

\* POST /lists/{l}/tasks, first half: insert the key row, lock the list row, read task_count.
\* A missing list is answered with 404 and rolls back, so it changes no state (stuttering).
AddBegin(k, l) ==
    /\ keyState[k] = "new"
    /\ exists[l]
    /\ lock[l] = NoKey
    /\ lock' = [lock EXCEPT ![l] = k]
    /\ keyState' = [keyState EXCEPT ![k] = "inflight"]
    /\ keyList' = [keyList EXCEPT ![k] = l]
    /\ snap' = [snap EXCEPT ![k] = count[l]]
    /\ UNCHANGED <<exists, count, seen>>
    /\ UNCHANGED taskVars
    /\ UNCHANGED historyVars

\* Second half, success: insert at position snap + 1, bump task_count, commit, release lock.
AddCommit(k) ==
    LET l == keyList[k] IN
    /\ keyState[k] = "inflight"
    /\ snap[k] < MaxTasks
    /\ count' = [count EXCEPT ![l] = snap[k] + 1]
    /\ taskList' = [taskList EXCEPT ![k] = l]
    /\ pos' = [pos EXCEPT ![k] = snap[k] + 1]
    /\ status' = [status EXCEPT ![k] = "open"]
    /\ version' = [version EXCEPT ![k] = 1]
    /\ keyState' = [keyState EXCEPT ![k] = "created"]
    /\ lock' = [lock EXCEPT ![l] = NoKey]
    /\ UNCHANGED <<exists, keyList, snap, seen>>
    /\ UNCHANGED historyVars

\* Second half, rejection (list full, 409) or storage failure (503): roll back.
\* The key row is rolled back too, so the same key may be sent again.
AddRollback(k) ==
    LET l == keyList[k] IN
    /\ keyState[k] = "inflight"
    /\ lock' = [lock EXCEPT ![l] = NoKey]
    /\ keyState' = [keyState EXCEPT ![k] = "new"]
    /\ keyList' = [keyList EXCEPT ![k] = NoList]
    /\ snap' = [snap EXCEPT ![k] = 0]
    /\ UNCHANGED <<exists, count, seen>>
    /\ UNCHANGED taskVars
    /\ UNCHANGED historyVars

\* PUT /lists/{l}/tasks/{k}/status with If-Match: seen[c][k] (FR-017, FR-018, FR-020).
\* s may equal the current status: a stale page can send either value.
Mark(c, k, s) ==
    /\ taskList[k] # NoList
    /\ seen[c][k] > 0
    /\ version[k] < MaxVersion
    /\ IF seen[c][k] = version[k]
          THEN \* compare-and-set succeeds
               /\ status' = [status EXCEPT ![k] = s]
               /\ version' = [version EXCEPT ![k] = version[k] + 1]
               /\ appliedFrom' = [appliedFrom EXCEPT ![k] = appliedFrom[k] \cup {seen[c][k]}]
               /\ updates' = [updates EXCEPT ![k] = updates[k] + 1]
               /\ seen' = [seen EXCEPT ![c][k] = version[k] + 1]
          ELSE \* 412 task-changed: the client is shown the current task
               /\ seen' = [seen EXCEPT ![c][k] = version[k]]
               /\ UNCHANGED <<status, version>>
               /\ UNCHANGED historyVars
    /\ UNCHANGED <<exists, count, lock, keyState, keyList, snap, taskList, pos>>

\* GET /lists/{l}: the client loads current versions (FR-009). Always enabled.
Reload(c) ==
    /\ seen' = [seen EXCEPT ![c] = [k \in Keys |-> version[k]]]
    /\ UNCHANGED <<exists, count, lock, keyState, keyList, snap>>
    /\ UNCHANGED taskVars
    /\ UNCHANGED historyVars

Next ==
    \/ \E l \in Lists : CreateList(l)
    \/ \E k \in Keys, l \in Lists : AddBegin(k, l)
    \/ \E k \in Keys : AddCommit(k) \/ AddRollback(k)
    \/ \E c \in Clients, k \in Keys, s \in Statuses : Mark(c, k, s)
    \/ \E c \in Clients : Reload(c)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Invariants. IDs I1-I8 match ../data-model.md.                           *)

TypeOK ==
    /\ exists \in [Lists -> BOOLEAN]
    /\ count \in [Lists -> 0..MaxTasks]
    /\ lock \in [Lists -> Keys \cup {NoKey}]
    /\ keyState \in [Keys -> KeyStates]
    /\ keyList \in [Keys -> Lists \cup {NoList}]
    /\ snap \in [Keys -> 0..MaxTasks]
    /\ taskList \in [Keys -> Lists \cup {NoList}]
    /\ pos \in [Keys -> 0..MaxTasks]
    /\ status \in [Keys -> Statuses]
    /\ version \in [Keys -> 0..MaxVersion]
    /\ seen \in [Clients -> [Keys -> 0..MaxVersion]]
    /\ appliedFrom \in [Keys -> SUBSET (1..MaxVersion)]
    /\ updates \in [Keys -> 0..MaxVersion]

TasksIn(l) == {k \in Keys : taskList[k] = l}

\* I1: task_count equals the number of tasks in the list (FR-016)
CountMatchesTasks == \A l \in Lists : count[l] = Cardinality(TasksIn(l))

\* I2: no list holds more than MaxTasks tasks (FR-023)
WithinLimit == \A l \in Lists : count[l] <= MaxTasks

\* I3: positions in a list are exactly 1..n, so unique and gap-free (FR-010)
PositionsContiguous == \A l \in Lists : {pos[k] : k \in TasksIn(l)} = 1..count[l]

\* I4: every task belongs to exactly one existing list (FR-012)
TasksOnlyInExistingLists == \A k \in Keys : taskList[k] # NoList => exists[taskList[k]]

\* I5: a submission creates at most one task, and only a committed submission has one (FR-015)
OneTaskPerKey == \A k \in Keys : (keyState[k] = "created") <=> (taskList[k] # NoList)

\* I6: at most one add holds a list's lock, and the holder is in flight on that list (FR-016)
LockHeldByOneAdd ==
    /\ \A l \in Lists : lock[l] # NoKey =>
           /\ keyState[lock[l]] = "inflight"
           /\ keyList[lock[l]] = l
    /\ \A k \in Keys : keyState[k] = "inflight" => lock[keyList[k]] = k

\* I7: no two accepted status changes were based on the same version the client saw,
\*     so no change silently overwrites another: no lost update (FR-018)
NoLostUpdate == \A k \in Keys : Cardinality(appliedFrom[k]) = updates[k]

\* I8: a task's version is 1 plus its accepted changes; clients never see a future version
\*     (FR-017, FR-020)
VersionMatchesHistory ==
    /\ \A k \in Keys : taskList[k] # NoList => version[k] = 1 + updates[k]
    /\ \A c \in Clients, k \in Keys : seen[c][k] <= version[k]

Symmetry == Permutations(Lists) \cup Permutations(Clients) \cup Permutations(Keys)

=============================================================================
