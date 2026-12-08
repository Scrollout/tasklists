---------------------------- MODULE UiYourLists ----------------------------
(***************************************************************************)
(* 003 US2 and FR-006 (with 001 FR-025 to FR-029): "Your lists" over any   *)
(* stored data, any sequence of create/open, storage that may refuse.      *)
(* Only requirements are modeled; the tests are out of scope.              *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    Addrs,       \* valid list addresses
    BadAddr,     \* sentinel: an address that is not valid (US2.1 "valid address")
    Garbage,     \* sentinel: stored text that holds no list of entries (US2.1 "any text")
    Limit,       \* 001 FR-025: at most 50 remembered lists (small value in the .cfg)
    MaxStored,   \* longest stored entry sequence tried
    MaxVisits    \* create/open steps tried

ASSUME Addrs # {} /\ BadAddr \notin Addrs /\ Garbage # BadAddr
ASSUME Limit \in Nat \ {0} /\ MaxStored \in Nat /\ MaxVisits \in Nat

Titles == {"", "x", "y"}                 \* "" is the empty (invalid) title
Entries == [addr : Addrs \cup {BadAddr}, title : Titles]
Valid(e) == e.addr \in Addrs /\ e.title # ""
StoreValues == {Garbage} \cup UNION {[1..n -> Entries] : n \in 0..MaxStored}

VARIABLES
    store,     \* what the browser storage holds
    readOk,    \* storage allows reads now
    writeOk,   \* storage allows writes now
    shown,     \* "Your lists" after the last home page open; <<>> = section hidden
    ev,        \* history variable: the last step (only records, never read by Next)
    visits

vars == <<store, readOk, writeOk, shown, ev, visits>>

Min(a, b) == IF a < b THEN a ELSE b
Take(s, n) == SubSeq(s, 1, Min(n, Len(s)))

\* Interpretation I1 (see report): drop invalid, keep first of each address, then cap.
RECURSIVE Dedup(_, _)
Dedup(s, seen) ==
    IF s = <<>> THEN <<>>
    ELSE LET e == Head(s)
         IN IF ~Valid(e) \/ e.addr \in seen THEN Dedup(Tail(s), seen)
            ELSE <<e>> \o Dedup(Tail(s), seen \cup {e.addr})

Remembered(s) == IF s = Garbage THEN <<>> ELSE Take(Dedup(s, {}), Limit)

Event(k, e, w, old) == [kind |-> k, entry |-> e, writeOk |-> w, old |-> old]
NoEntry == [addr |-> BadAddr, title |-> ""]

TypeOK ==
    /\ store \in StoreValues
    /\ readOk \in BOOLEAN /\ writeOk \in BOOLEAN
    /\ shown \in Seq(Entries)
    /\ ev \in [kind : {"init", "open", "visit", "storage"}, entry : Entries,
               writeOk : BOOLEAN, old : Seq(Entries)]
    /\ visits \in 0..MaxVisits

Init ==
    /\ store \in StoreValues
    /\ readOk \in BOOLEAN /\ writeOk \in BOOLEAN
    /\ shown = <<>>
    /\ ev = Event("init", NoEntry, TRUE, <<>>)
    /\ visits = 0

\* Storage may start or stop refusing at any point (US2.4).
Storage ==
    /\ readOk' \in BOOLEAN /\ writeOk' \in BOOLEAN
    /\ ev' = Event("storage", NoEntry, TRUE, <<>>)
    /\ UNCHANGED <<store, shown, visits>>

\* The home page opens (US2.1, US2.2; 001 FR-026, FR-027, FR-029).
OpenCommon ==
    /\ ev' = Event("open", NoEntry, TRUE, <<>>)
    /\ UNCHANGED <<store, readOk, writeOk, visits>>

OpenRefused == OpenCommon /\ ~readOk /\ shown' = <<>>
OpenGarbage == OpenCommon /\ readOk /\ store = Garbage /\ shown' = <<>>
OpenReadable == OpenCommon /\ readOk /\ store # Garbage /\ shown' = Remembered(store)

\* The user creates or opens a list (US2.3; 001 FR-025).
VisitCommon(e) ==
    /\ visits < MaxVisits
    /\ visits' = visits + 1
    /\ UNCHANGED <<readOk, writeOk, shown>>

Base == IF readOk THEN Remembered(store) ELSE <<>>

\* Storage accepts the write: the list comes first, once, at most Limit remain.
VisitWritten(e) ==
    /\ VisitCommon(e) /\ writeOk
    /\ LET NotE(x) == x.addr # e.addr
       IN store' = Take(<<e>> \o SelectSeq(Base, NotE), Limit)
    /\ ev' = Event("visit", e, TRUE, Base)

\* Storage refuses the write: nothing is stored; the visit itself goes on.
VisitRefused(e) ==
    /\ VisitCommon(e) /\ ~writeOk
    /\ UNCHANGED store
    /\ ev' = Event("visit", e, FALSE, Base)

Next ==
    \/ Storage
    \/ OpenRefused \/ OpenGarbage \/ OpenReadable
    \/ \E a \in Addrs, t \in {"x", "y"} :
          LET e == [addr |-> a, title |-> t] IN VisitWritten(e) \/ VisitRefused(e)

Spec == Init /\ [][Next]_vars

\* ----------------------------------------------------------------------
\* Invariants (state predicates)
\* ----------------------------------------------------------------------

\* US2.1 / 001 FR-026: at most 50 lists, each once, each valid. An empty
\* sequence means the section is hidden (001 FR-027).
ShownWellFormed ==
    /\ Len(shown) <= Limit
    /\ \A i \in 1..Len(shown) : Valid(shown[i])
    /\ \A i, j \in 1..Len(shown) : i # j => shown[i].addr # shown[j].addr

\* FR-006 / 001 FR-025: the stored value never exceeds the limit after a write.
\* (Initial stored data may exceed it: US2.1 "any text".)
WroteWithinLimit ==
    ev.kind = "visit" /\ ev.writeOk => Len(store) <= Limit

\* ----------------------------------------------------------------------
\* Action properties (rules about transitions); run as PROPERTY
\* ----------------------------------------------------------------------

\* Index of the first valid entry with address a in the stored sequence.
FirstIdx(a) ==
    CHOOSE i \in 1..Len(store) :
        /\ Valid(store[i]) /\ store[i].addr = a
        /\ \A j \in 1..(i - 1) : ~(Valid(store[j]) /\ store[j].addr = a)

ValidAddrs == {store[i].addr : i \in {k \in 1..Len(store) : Valid(store[k])}}

\* US2.1, US2.2; 001 FR-026, FR-029: opening the home page.
OpenRule ==
    [][ev'.kind = "open" =>
        IF ~readOk \/ store = Garbage
        THEN shown' = <<>>        \* no error, section hidden (001 FR-029)
        ELSE /\ Len(shown') = Min(Limit, Cardinality(ValidAddrs))  \* US2.2 first 50 valid, each once
             /\ \A i \in 1..Len(shown') : shown'[i] = store[FirstIdx(shown'[i].addr)]
             /\ \A i, j \in 1..Len(shown') : i < j =>
                    FirstIdx(shown'[i].addr) < FirstIdx(shown'[j].addr)  \* order kept
             /\ \A a \in ValidAddrs :
                    (shown' # <<>> /\ FirstIdx(a) <= FirstIdx(shown'[Len(shown')].addr))
                        => a \in {shown'[i].addr : i \in 1..Len(shown')} \* nothing valid skipped
    ]_vars

\* US2.3; 001 FR-025, FR-026: creating or opening a list.
VisitRule ==
    [][(ev'.kind = "visit" /\ ev'.writeOk) =>
        LET others == SelectSeq(ev'.old, LAMBDA x : x.addr # ev'.entry.addr)
            n == store'
        IN /\ n[1] = ev'.entry                                  \* it comes first
           /\ \A i \in 2..Len(n) : n[i].addr # ev'.entry.addr   \* appears once
           /\ Len(n) = Min(Limit, 1 + Len(others))              \* at most 50 remain
           /\ Tail(n) = SubSeq(others, 1, Len(n) - 1)           \* others keep their order
    ]_vars

\* US2.4; 001 FR-029: a refused write changes nothing and does not stop the visit.
RefusedWriteRule ==
    [][(ev'.kind = "visit" /\ ~ev'.writeOk) => store' = store]_vars

\* Only the steps named in the spec change what "Your lists" shows.
ShownChangesOnlyOnOpen == [][shown' # shown => ev'.kind = "open"]_vars

=============================================================================
