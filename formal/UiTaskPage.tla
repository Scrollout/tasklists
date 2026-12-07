---------------------------- MODULE UiTaskPage -----------------------------
(***************************************************************************)
(* 003 US3 scenario 3, FR-007 second clause (with 001 FR-005, FR-010,      *)
(* FR-016, FR-017, FR-018, FR-020): status changes and task additions are  *)
(* sent, their responses arrive in any order; every stored task shows      *)
(* exactly once, in stored order, with the last status System returned to  *)
(* the page; a change by another user shows only after the page's next     *)
(* request for that task.                                                  *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    Tasks,      \* task identities
    MaxMsgs,    \* responses created in total
    NoTask      \* sentinel: task not stored

ASSUME Tasks # {} /\ MaxMsgs \in Nat \ {0} /\ NoTask \notin Tasks

Statuses == {"open", "done"}

VARIABLES
    stored,     \* the server's tasks in stored order
    st,         \* the server's status per task
    net,        \* responses in flight (a set; each has its own rid)
    rid,        \* responses created so far
    view,       \* what the page shows: sequence of [id, pos, status]
    lastRet,    \* history variable: status in the last response delivered per task
    delivered,  \* history variable: tasks the page got a response for
    ev          \* history variable: last step

vars == <<stored, st, net, rid, view, lastRet, delivered, ev>>

Resp == [rid : 1..MaxMsgs, id : Tasks, pos : 1..Cardinality(Tasks), status : Statuses]
ViewRec == [id : Tasks, pos : 1..Cardinality(Tasks), status : Statuses]

TypeOK ==
    /\ stored \in Seq(Tasks)
    /\ st \in [Tasks -> Statuses \cup {NoTask}]
    /\ net \subseteq Resp
    /\ rid \in 0..MaxMsgs
    /\ view \in Seq(ViewRec)
    /\ lastRet \in [Tasks -> Statuses \cup {NoTask}]
    /\ delivered \subseteq Tasks
    /\ ev \in [kind : {"init", "server", "deliver"}, id : Tasks \cup {NoTask}]

Init ==
    /\ stored = <<>>
    /\ st = [t \in Tasks |-> NoTask]
    /\ net = {}
    /\ rid = 0
    /\ view = <<>>
    /\ lastRet = [t \in Tasks |-> NoTask]
    /\ delivered = {}
    /\ ev = [kind |-> "init", id |-> NoTask]

PosOf(t) == CHOOSE i \in 1..Len(stored) : stored[i] = t
Respond(t, s) == [rid |-> rid + 1, id |-> t, pos |-> PosOf(t), status |-> s]

\* The page adds a task (001 FR-005): stored open at the end; the response comes back later.
PageAdd(t) ==
    /\ rid < MaxMsgs /\ t \notin {stored[i] : i \in 1..Len(stored)}  \* not stored yet
    /\ stored' = Append(stored, t)
    /\ st' = [st EXCEPT ![t] = "open"]
    /\ net' = net \cup {[rid |-> rid + 1, id |-> t, pos |-> Len(stored) + 1, status |-> "open"]}
    /\ rid' = rid + 1
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<view, lastRet, delivered>>

\* The same submission reaches the server again (001 FR-015): the stored task comes back again.
PageResend(t) ==
    /\ rid < MaxMsgs /\ t \in {stored[i] : i \in 1..Len(stored)}
    /\ net' = net \cup {Respond(t, st[t])}
    /\ rid' = rid + 1
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<stored, st, view, lastRet, delivered>>

\* The page changes a task's status (001 FR-017, FR-020); conflicts are the
\* UiStatusControl module's subject, so this module keeps only accepted changes.
PageSet(t, s) ==
    /\ rid < MaxMsgs /\ t \in {view[i].id : i \in 1..Len(view)}
    /\ st' = [st EXCEPT ![t] = s]
    /\ net' = net \cup {Respond(t, s)}
    /\ rid' = rid + 1
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<stored, view, lastRet, delivered>>

\* Another user changes or adds a task: the page gets no response (001 FR-016, FR-018).
OtherSet(t, s) ==
    /\ t \in {stored[i] : i \in 1..Len(stored)}
    /\ st' = [st EXCEPT ![t] = s]
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<stored, net, rid, view, lastRet, delivered>>

OtherAdd(t) ==
    /\ t \notin {stored[i] : i \in 1..Len(stored)}
    /\ stored' = Append(stored, t)
    /\ st' = [st EXCEPT ![t] = "open"]
    /\ ev' = [kind |-> "server", id |-> t]
    /\ UNCHANGED <<net, rid, view, lastRet, delivered>>

\* The page merges a delivered response: one entry per task, placed by stored position,
\* status = the response's status.
Merge(v, r) ==
    IF \E i \in 1..Len(v) : v[i].id = r.id
    THEN [i \in 1..Len(v) |-> IF v[i].id = r.id THEN [v[i] EXCEPT !.status = r.status] ELSE v[i]]
    ELSE LET k == Cardinality({i \in 1..Len(v) : v[i].pos < r.pos})
         IN SubSeq(v, 1, k) \o <<[id |-> r.id, pos |-> r.pos, status |-> r.status]>>
              \o SubSeq(v, k + 1, Len(v))

\* Any in-flight response arrives next (any order).
Known(r) == \E i \in 1..Len(view) : view[i].id = r.id
LaterShown(r) == \E i \in 1..Len(view) : view[i].pos > r.pos

Deliver(r) ==
    /\ r \in net
    /\ net' = net \ {r}
    /\ view' = Merge(view, r)
    /\ lastRet' = [lastRet EXCEPT ![r.id] = r.status]
    /\ delivered' = delivered \cup {r.id}
    /\ ev' = [kind |-> "deliver", id |-> r.id]
    /\ UNCHANGED <<stored, st, rid>>

DeliverAppend == \E r \in net : ~Known(r) /\ ~LaterShown(r) /\ Deliver(r)
DeliverEarlier == \E r \in net : ~Known(r) /\ LaterShown(r) /\ Deliver(r)  \* arrives after a later task
DeliverUpdate == \E r \in net : Known(r) /\ Deliver(r)

Next ==
    \/ \E t \in Tasks : PageAdd(t) \/ PageResend(t) \/ OtherAdd(t)
    \/ \E t \in Tasks, s \in Statuses : PageSet(t, s) \/ OtherSet(t, s)
    \/ DeliverAppend \/ DeliverEarlier \/ DeliverUpdate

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

\* FR-007 / US3.3: every task the page got a response for shows (none is lost).
NoTaskLost == \A t \in delivered : \E i \in 1..Len(view) : view[i].id = t

\* FR-007 / US3.3: each shown task has the last status System returned to the page.
LastReturnedStatus == \A i \in 1..Len(view) : view[i].status = lastRet[view[i].id]

\* ----------------------------------------------------------------------
\* Action property
\* ----------------------------------------------------------------------

\* US3.3: a change by another user shows only after the page's next request for
\* that task: what the page shows changes only when a response is delivered.
ShowsOnlyAfterResponse == [][view' # view => ev'.kind = "deliver"]_vars

=============================================================================
