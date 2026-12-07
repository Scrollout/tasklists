---------------------------- MODULE UiListLoads ----------------------------
(***************************************************************************)
(* 003 US3 scenarios 1 and 2, FR-007 first clause (with 001 FR-009,        *)
(* FR-012, FR-014): the list page shows the outcome of the load requested  *)
(* last, whatever order the responses arrive in.                           *)
(***************************************************************************)
EXTENDS Naturals

CONSTANTS
    Lists,      \* list addresses a user can open
    MaxLoads,   \* load requests tried
    Blank,      \* sentinel: nothing requested yet
    Loading     \* sentinel: latest load requested, no response yet (interpretation I1)

ASSUME Lists # {} /\ MaxLoads \in Nat \ {0} /\ Blank # Loading

Outcomes == {"ok", "notfound", "fail"}   \* 001 FR-009, FR-012, FR-014
Ids == 1..MaxLoads

VARIABLES
    n,         \* number of load requests so far; request n is the latest
    listOf,    \* listOf[i]: the list request i asked for
    arrived,   \* ids whose response arrived
    got,       \* history variable: got[i] = outcome of request i once arrived
    page,      \* what the page shows
    ev         \* history variable: last step

vars == <<n, listOf, arrived, got, page, ev>>

NoOut == "none"
Shown == [req : Ids, list : Lists, out : Outcomes]

TypeOK ==
    /\ n \in 0..MaxLoads
    /\ listOf \in [Ids -> Lists \cup {NoOut}]
    /\ arrived \subseteq Ids
    /\ got \in [Ids -> Outcomes \cup {NoOut}]
    /\ page \in {Blank, Loading} \cup Shown
    /\ ev \in [kind : {"init", "request", "deliver"}, id : 0..MaxLoads]

Init ==
    /\ n = 0
    /\ listOf = [i \in Ids |-> NoOut]
    /\ arrived = {}
    /\ got = [i \in Ids |-> NoOut]
    /\ page = Blank
    /\ ev = [kind |-> "init", id |-> 0]

\* The user opens (or reloads) a list page.
Request(l) ==
    /\ n < MaxLoads
    /\ n' = n + 1
    /\ listOf' = [listOf EXCEPT ![n + 1] = l]
    /\ page' = Loading
    /\ ev' = [kind |-> "request", id |-> n + 1]
    /\ UNCHANGED <<arrived, got>>

\* A response for request i arrives, in any order (US3.1, US3.2).
Deliver(i, o) ==
    /\ i \in 1..n /\ i \notin arrived
    /\ arrived' = arrived \cup {i}
    /\ got' = [got EXCEPT ![i] = o]
    /\ ev' = [kind |-> "deliver", id |-> i]
    /\ UNCHANGED <<n, listOf>>

DeliverLatest(i, o) ==
    /\ Deliver(i, o) /\ i = n
    /\ page' = [req |-> i, list |-> listOf[i], out |-> o]

DeliverStale(i, o) ==
    /\ Deliver(i, o) /\ i < n
    /\ UNCHANGED page

Next ==
    \/ \E l \in Lists : Request(l)
    \/ \E i \in Ids, o \in Outcomes : DeliverLatest(i, o)
    \/ \E i \in Ids, o \in Outcomes : DeliverStale(i, o)

Spec == Init /\ [][Next]_vars

\* ----------------------------------------------------------------------
\* Invariants
\* ----------------------------------------------------------------------

\* US3.1: the page never shows an earlier request's list or outcome.
NeverShowsEarlierLoad ==
    page \in Shown => /\ page.req = n /\ page.list = listOf[n]

\* US3.2 / FR-007: once the latest load's response arrived, the page shows its outcome.
ShowsLatestOutcome ==
    (n > 0 /\ n \in arrived) => page = [req |-> n, list |-> listOf[n], out |-> got[n]]

\* Interpretation I1: until the latest response arrives, nothing of an earlier
\* load stays on the page.
LoadingUntilLatestArrives ==
    (n > 0 /\ n \notin arrived) => page = Loading

\* ----------------------------------------------------------------------
\* Action property
\* ----------------------------------------------------------------------

\* The page changes only when a new load is requested or the latest load's response arrives.
PageChangesOnlyByLatest ==
    [][page' # page => \/ ev'.kind = "request"
                       \/ (ev'.kind = "deliver" /\ ev'.id = n')]_vars

=============================================================================
