---------------------------- MODULE UiSaveForm -----------------------------
(***************************************************************************)
(* 003 US4 scenarios 1 to 3, FR-008 (form part), with 001 FR-005, FR-013,  *)
(* FR-015: a form that saves, over any sequence of typing, submits, and    *)
(* responses (saved, rejected, failed, lost).                              *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    Texts,       \* non-empty texts the user can type
    MaxSubmits   \* submit steps tried

ASSUME Texts # {} /\ "" \notin Texts /\ MaxSubmits \in Nat \ {0}

Fields == Texts \cup {""}
Results == {"saved", "rejected", "failed", "lost"}
\* Interpretation I1: every result except "saved" is a "failure" (US4.1).
Failures == Results \ {"saved"}

NoLast == [key |-> 0, text |-> "", res |-> "none"]
NoSub == [key |-> 0, text |-> ""]

VARIABLES
    field,      \* the text in the field
    inflight,   \* saves sent and not answered
    nkey,       \* submissions started; the newest submission key
    subs,       \* submit steps taken
    last,       \* history variable: the last answered submission and its result
    stored,     \* what the server stored, once per submission key (001 FR-015)
    ev          \* history variable: last step

vars == <<field, inflight, nkey, subs, last, stored, ev>>

Subs == [key : 1..MaxSubmits, text : Texts \cup {""}]

TypeOK ==
    /\ field \in Fields
    /\ inflight \subseteq Subs
    /\ nkey \in 0..MaxSubmits /\ subs \in 0..MaxSubmits
    /\ last \in [key : 0..MaxSubmits, text : Fields, res : Results \cup {"none"}]
    /\ stored \in Seq(Subs)
    /\ ev \in [kind : {"init", "type", "submit", "respond"},
               prev : [key : 0..MaxSubmits, text : Fields, res : Results \cup {"none"}],
               sub : [key : 0..MaxSubmits, text : Fields],
               res : Results \cup {"none"}]

Init ==
    /\ field = ""
    /\ inflight = {}
    /\ nkey = 0 /\ subs = 0
    /\ last = NoLast
    /\ stored = <<>>
    /\ ev = [kind |-> "init", prev |-> NoLast, sub |-> NoSub, res |-> "none"]

Typing(x) ==
    /\ field' = x
    /\ ev' = [kind |-> "type", prev |-> NoLast, sub |-> NoSub, res |-> "none"]
    /\ UNCHANGED <<inflight, nkey, subs, last, stored>>

\* Same submission after a failure with unchanged text; otherwise a new one (US4.1).
ReusesKey == last.res \in Failures /\ last.text = field

\* At most one save in flight: a submit while one is in flight does nothing (US4.3, I2).
Send(newKey) ==
    /\ inflight = {} /\ subs < MaxSubmits
    /\ LET k == IF newKey THEN nkey + 1 ELSE last.key
           s == [key |-> k, text |-> field]
       IN /\ inflight' = {s}
          /\ ev' = [kind |-> "submit", prev |-> last, sub |-> s, res |-> "none"]
    /\ nkey' = IF newKey THEN nkey + 1 ELSE nkey
    /\ subs' = subs + 1
    /\ UNCHANGED <<field, last, stored>>

SubmitRetry == ReusesKey /\ Send(FALSE)
SubmitNew == ~ReusesKey /\ Send(TRUE)

\* Server side of 001 FR-015: one stored submission per key.
Store(s) == IF \E i \in 1..Len(stored) : stored[i].key = s.key THEN stored ELSE Append(stored, s)

RespondCommon(s, o) ==
    /\ s \in inflight
    /\ inflight' = {}
    /\ last' = [key |-> s.key, text |-> s.text, res |-> o]
    /\ ev' = [kind |-> "respond", prev |-> NoLast, sub |-> s, res |-> o]
    /\ UNCHANGED <<nkey, subs>>

\* 001 FR-005 clears the field; US4.2: text typed meanwhile stays.
RespondSaved(s) ==
    /\ RespondCommon(s, "saved")
    /\ stored' = Store(s)
    /\ field' = IF field = s.text THEN "" ELSE field

RespondNotSaved(s, o) ==
    /\ RespondCommon(s, o)
    /\ UNCHANGED <<stored, field>>

\* No response; the server may have stored it (001 FR-015 retry after a lost response).
RespondLostStored(s) ==
    /\ RespondCommon(s, "lost")
    /\ stored' = Store(s)
    /\ UNCHANGED field

RespondLostNotStored(s) ==
    /\ RespondCommon(s, "lost")
    /\ UNCHANGED <<stored, field>>

Saved == \E s \in inflight : RespondSaved(s)
Rejected == \E s \in inflight : RespondNotSaved(s, "rejected")
Failed == \E s \in inflight : RespondNotSaved(s, "failed")
LostStored == \E s \in inflight : RespondLostStored(s)
LostNotStored == \E s \in inflight : RespondLostNotStored(s)

Next ==
    \/ \E x \in Fields : Typing(x)
    \/ SubmitRetry \/ SubmitNew
    \/ Saved \/ Rejected \/ Failed \/ LostStored \/ LostNotStored

Spec == Init /\ [][Next]_vars

\* ----------------------------------------------------------------------
\* Invariants
\* ----------------------------------------------------------------------

\* US4.3: at most one save of the form is in flight.
AtMostOneInFlight == Cardinality(inflight) <= 1

\* 001 FR-015 through the UI keys (US4.1): no submission is stored twice.
StoredOncePerSubmission ==
    \A i, j \in 1..Len(stored) : i # j => stored[i].key # stored[j].key

\* ----------------------------------------------------------------------
\* Action properties
\* ----------------------------------------------------------------------

\* US4.1 (001 FR-015): unchanged text after a failure is the same submission;
\* changed text, or any text after a success, is a new one.
KeyRule ==
    [][ev'.kind = "submit" =>
        (ev'.sub.key = ev'.prev.key
            <=> (ev'.prev.res \in Failures /\ ev'.prev.text = ev'.sub.text))]_vars

\* US4.3: a save starts only when none is in flight.
OneAtATime == [][ev'.kind = "submit" => inflight = {}]_vars

\* US4.2 (001 FR-005): after a success, text typed meanwhile stays; unchanged text is cleared.
SuccessRule ==
    [][(ev'.kind = "respond" /\ ev'.res = "saved") =>
        field' = IF field = ev'.sub.text THEN "" ELSE field]_vars

\* 001 FR-013: after a failure or lost response, the text stays, nothing counts
\* as saved by the form, and the user can submit again (nothing in flight).
FailureRule ==
    [][(ev'.kind = "respond" /\ ev'.res \in Failures) =>
        /\ field' = field
        /\ inflight' = {}]_vars

=============================================================================
