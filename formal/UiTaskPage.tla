---------------------------- MODULE UiTaskPage -----------------------------
(***************************************************************************)
(* 003 US3 scenario 3, FR-007 second clause (with 001 FR-005, FR-010,      *)
(* FR-015, FR-016, FR-017, FR-018, FR-020): status changes (one per task   *)
(* at a time, US4.3) and task additions are sent, their responses arrive   *)
(* in any order; every task System returned to the page shows exactly      *)
(* once, in stored order, with the status of the newest version System     *)
(* returned; an older response is ignored; a task another user adds or     *)
(* changes shows only after the page's next request (clarified 2026-12-07).*)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    Tasks,      \* task identities
    MaxMsgs,    \* responses created in total
    MaxVer,     \* versions tried (002 FR-003: at the maximum no change is stored)
    NoTask      \* sentinel: task not stored

ASSUME Tasks # {} /\ MaxMsgs \in Nat \ {0} /\ MaxVer \in Nat \ {0} /\ NoTask \notin Tasks

Statuses == {"open", "done"}
Kinds == {"add", "set"}

VARIABLES
    stored,     \* the server's tasks in stored order
    st,         \* the server's status per task
    ver,        \* the server's version per task (002 Key Entities: starts at 1)
    net,        \* responses in flight (a set; each has its own rid)
    rid,        \* responses created so far
    view,       \* what the page shows: sequence of [id, pos, status, ver]
    newest,     \* history variable: newest version returned to the page per task
    delivered,  \* history variable: tasks the page got a response for
    ev          \* history variable: last step

vars == <<stored, st, ver, net, rid, view, newest, delivered, ev>>

Resp == [rid : 1..MaxMsgs, kind : Kinds, id : Tasks, pos : 1..Cardinality(Tasks),
         status : Statuses, ver : 1..MaxVer]
ViewRec == [id : Tasks, pos : 1..Cardinality(Tasks), status : Statuses, ver : 1..MaxVer]
NoneYet == [status |-> NoTask, ver |-> 0]

TypeOK ==
    /\ stored \in Seq(Tasks)
    /\ st \in [Tasks -> Statuses \cup {NoTask}]
    /\ ver \in [Tasks -> 0..MaxVer]
    /\ net \subseteq Resp
    /\ rid \in 0..MaxMsgs
    /\ view \in Seq(ViewRec)
    /\ newest \in [Tasks -> [status : Statuses \cup {NoTask}, ver : 0..MaxVer]]
    /\ delivered \subseteq Tasks
    /\ ev \in [kind : {"init", "server", "deliver"}, id : Tasks \cup {NoTask}]

Init ==
    /\ stored = <<>>
    /\ st = [t \in Tasks |-> NoTask]
    /\ ver = [t \in Tasks |-> 0]
    /\ net = {}
    /\ rid = 0
    /\ view = <<>>
    /\ newest = [t \in Tasks |-> NoneYet]
    /\ delivered = {}
    /\ ev = [kind |-> "init", id |-> NoTask]

IsStored(t) == t \in {stored[i] : i \in 1..Len(stored)}
PosOf(t) == CHOOSE i \in 1..Len(stored) : stored[i] = t
Shown(t) == {i \in 1..Len(view) : view[i].id = t}
ShownVer(t) == IF Shown(t) = {} THEN 0 ELSE view[CHOOSE i \in Shown(t) : TRUE].ver

\* The page adds a task (001 FR-005): stored open at version 1, at the end.
PageAdd(t) ==
    /\ rid < MaxMsgs /\ ~IsStored(t)
    /\ stored' = Append(stored, t)
    /\ st' = [st EXCEPT ![t] = "open"]
    /\ ver' = [ver EXCEPT ![t] = 1]
    /\ net' = net \cup {[rid |-> rid + 1, kind |-> "add", id |-> t, pos |-> Len(stored) + 1,
                         status |-> "open", ver |-> 1]}
    /\ rid' = rid + 1
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<view, newest, delivered>>

\* The same add submission reaches the server again (001 FR-015): System replays
\* the stored result, the task as first stored (open, version 1).
PageResend(t) ==
    /\ rid < MaxMsgs /\ IsStored(t)
    /\ net' = net \cup {[rid |-> rid + 1, kind |-> "add", id |-> t, pos |-> PosOf(t),
                         status |-> "open", ver |-> 1]}
    /\ rid' = rid + 1
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<stored, st, ver, view, newest, delivered>>

\* The page changes the status of a shown task (001 FR-017, FR-020), at most one
\* change per task in flight (US4.3). Conflicts are the UiStatusControl module's
\* subject, so this module keeps only accepted changes: the page's version is current.
PageSet(t, s) ==
    /\ rid < MaxMsgs /\ Shown(t) # {}
    /\ ~\E r \in net : r.id = t /\ r.kind = "set"
    /\ ShownVer(t) = ver[t] /\ ver[t] < MaxVer
    /\ st' = [st EXCEPT ![t] = s]
    /\ ver' = [ver EXCEPT ![t] = ver[t] + 1]
    /\ net' = net \cup {[rid |-> rid + 1, kind |-> "set", id |-> t, pos |-> PosOf(t),
                         status |-> s, ver |-> ver[t] + 1]}
    /\ rid' = rid + 1
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<stored, view, newest, delivered>>

\* Another user changes or adds a task: the page gets no response (001 FR-016, FR-018).
OtherSet(t, s) ==
    /\ IsStored(t) /\ ver[t] < MaxVer
    /\ st' = [st EXCEPT ![t] = s]
    /\ ver' = [ver EXCEPT ![t] = ver[t] + 1]
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<stored, net, rid, view, newest, delivered>>

OtherAdd(t) ==
    /\ ~IsStored(t)
    /\ stored' = Append(stored, t)
    /\ st' = [st EXCEPT ![t] = "open"]
    /\ ver' = [ver EXCEPT ![t] = 1]
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<net, rid, view, newest, delivered>>

\* The page merges a delivered response: one entry per task, placed by stored
\* position; a response older than or equal to the shown version is ignored (FR-007).
Merge(v, r) ==
    IF \E i \in 1..Len(v) : v[i].id = r.id
    THEN [i \in 1..Len(v) |->
            IF v[i].id = r.id /\ r.ver > v[i].ver
            THEN [v[i] EXCEPT !.status = r.status, !.ver = r.ver]
            ELSE v[i]]
    ELSE LET k == Cardinality({i \in 1..Len(v) : v[i].pos < r.pos})
         IN SubSeq(v, 1, k) \o <<[id |-> r.id, pos |-> r.pos, status |-> r.status, ver |-> r.ver]>>
              \o SubSeq(v, k + 1, Len(v))

Known(r) == Shown(r.id) # {}
LaterShown(r) == \E i \in 1..Len(view) : view[i].pos > r.pos

Deliver(r) ==
    /\ r \in net
    /\ net' = net \ {r}
    /\ view' = Merge(view, r)
    /\ newest' = IF r.ver > newest[r.id].ver
                 THEN [newest EXCEPT ![r.id] = [status |-> r.status, ver |-> r.ver]]
                 ELSE newest
    /\ delivered' = delivered \cup {r.id}
    /\ ev' = [kind |-> "deliver", id |-> r.id]
    /\ UNCHANGED <<stored, st, ver, rid>>

DeliverAppend == \E r \in net : ~Known(r) /\ ~LaterShown(r) /\ Deliver(r)
DeliverEarlier == \E r \in net : ~Known(r) /\ LaterShown(r) /\ Deliver(r)  \* arrives after a later task
DeliverNewer == \E r \in net : Known(r) /\ r.ver > ShownVer(r.id) /\ Deliver(r)
DeliverOlder == \E r \in net : Known(r) /\ r.ver <= ShownVer(r.id) /\ Deliver(r)  \* ignored

Next ==
    \/ \E t \in Tasks : PageAdd(t) \/ PageResend(t) \/ OtherAdd(t)
    \/ \E t \in Tasks, s \in Statuses : PageSet(t, s) \/ OtherSet(t, s)
    \/ DeliverAppend \/ DeliverEarlier \/ DeliverNewer \/ DeliverOlder

Spec == Init /\ [][Next]_vars

\* ----------------------------------------------------------------------
\* Invariants
\* ----------------------------------------------------------------------

\* FR-007 / US3.3: each task shows exactly once, in stored order.
ShownOnceInStoredOrder ==
    \A i, j \in 1..Len(view) : i < j => view[i].pos < view[j].pos

\* Every task shown is a stored task at its stored position (001 FR-010).
ShownTasksAreStored ==
    \A i \in 1..Len(view) : view[i].pos <= Len(stored) /\ stored[view[i].pos] = view[i].id

\* FR-007 / US3.3: every task System returned to the page shows (none is lost).
NoTaskLost == \A t \in delivered : Shown(t) # {}

\* FR-007 / US3.3, US4.4: each shown task has the status of the newest version
\* System returned to the page.
NewestReturnedStatus ==
    \A i \in 1..Len(view) :
        view[i].status = newest[view[i].id].status /\ view[i].ver = newest[view[i].id].ver

\* US4.3: at most one status change per task in flight.
OneChangePerTask ==
    \A r1, r2 \in net : (r1.kind = "set" /\ r2.kind = "set" /\ r1.id = r2.id) => r1 = r2

\* ----------------------------------------------------------------------
\* Action properties
\* ----------------------------------------------------------------------

\* US3.3: a change by another user shows only after the page's next request for
\* that task: what the page shows changes only when a response is delivered.
ShowsOnlyAfterResponse == [][view' # view => ev'.kind = "deliver"]_vars

\* FR-007 (clarified 2026-12-07): a shown task never goes back to an older version.
NeverOlderVersion ==
    [][\A i \in 1..Len(view) : \A j \in 1..Len(view') :
         view'[j].id = view[i].id => view'[j].ver >= view[i].ver]_vars

=============================================================================
