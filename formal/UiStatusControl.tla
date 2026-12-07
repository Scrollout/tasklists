-------------------------- MODULE UiStatusControl --------------------------
(***************************************************************************)
(* 003 US4 scenarios 4 to 7, FR-008 (status control part), FR-005 (with    *)
(* 001 FR-017 to FR-020): one task's status control over any sequence of   *)
(* clicks, retries, responses, and changes by another user.                *)
(***************************************************************************)
EXTENDS Naturals

CONSTANTS
    MaxVer,    \* versions tried (bounds changes)
    MaxClicks  \* click steps tried

ASSUME MaxVer \in Nat \ {0} /\ MaxClicks \in Nat \ {0}

Statuses == {"open", "done"}
Other(s) == IF s = "open" THEN "done" ELSE "open"
\* What the server answers (001 FR-017 to FR-019; 003 FR-005, US4.5 to US4.7).
\* "conflictBad": a conflict whose current task does not match the API contract.
Answers == {"stored", "conflict", "conflictBad", "notfound", "failed", "lost"}

VARIABLES
    sStatus, sVer,   \* the server's status and version of the task
    shown, pVer,     \* the status shown and the version the page last got
    ctl,             \* "idle", "inflight", "retry" (retry offered), "locked" (reload needed)
    req,             \* the request in flight
    msg,             \* "none", "savefailed", "reload"
    notice,          \* the "changed by another user" notice is shown
    confirmed,       \* history variable: the last status System returned to the page
    lastReq,         \* history variable: the last request sent
    nkey, clicks,
    ev               \* history variable: last step

vars == <<sStatus, sVer, shown, pVer, ctl, req, msg, notice, confirmed, lastReq, nkey, clicks, ev>>

Req == [key : 0..MaxClicks, target : Statuses, ver : 0..MaxVer]
NoReq == [key |-> 0, target |-> "open", ver |-> 0]

TypeOK ==
    /\ sStatus \in Statuses /\ sVer \in 0..MaxVer
    /\ shown \in Statuses /\ pVer \in 0..MaxVer
    /\ ctl \in {"idle", "inflight", "retry", "locked"}
    /\ req \in Req /\ lastReq \in Req
    /\ msg \in {"none", "savefailed", "reload"}
    /\ notice \in BOOLEAN
    /\ confirmed \in Statuses
    /\ nkey \in 0..MaxClicks /\ clicks \in 0..MaxClicks
    /\ ev \in [kind : {"init", "click", "answer", "reload", "other"}, ans : Answers \cup {"none"},
               cur : Statuses]

Init ==
    /\ sStatus = "open" /\ sVer = 0
    /\ shown = "open" /\ pVer = 0
    /\ ctl = "idle" /\ req = NoReq /\ lastReq = NoReq
    /\ msg = "none" /\ notice = FALSE
    /\ confirmed = "open"
    /\ nkey = 0 /\ clicks = 0
    /\ ev = [kind |-> "init", ans |-> "none", cur |-> "open"]

\* The user clicks the control, or retries after a failure (US4.5): a retry sends
\* the same change as the same submission; a fresh click is a new submission.
Send(retry) ==
    /\ clicks < MaxClicks
    /\ LET k == IF retry THEN lastReq.key ELSE nkey + 1
           r == [key |-> k, target |-> Other(shown), ver |-> pVer]
       IN /\ req' = r /\ lastReq' = r
    /\ nkey' = IF retry THEN nkey ELSE nkey + 1
    /\ clicks' = clicks + 1
    /\ ctl' = "inflight"
    /\ notice' = FALSE      \* interpretation I3: the notice clears on the next click
    /\ msg' = "none"
    /\ ev' = [kind |-> "click", ans |-> "none", cur |-> sStatus]
    /\ UNCHANGED <<sStatus, sVer, shown, pVer, confirmed>>

ClickFresh == ctl = "idle" /\ Send(FALSE)
ClickRetry == ctl = "retry" /\ Send(TRUE)

\* Another user changes the task after the page loaded it (001 FR-018).
OtherChange ==
    /\ sVer < MaxVer
    /\ (sStatus' = Other(sStatus) \/ sStatus' = sStatus)   \* same status still changes the version
    /\ sVer' = sVer + 1
    /\ ev' = [kind |-> "other", ans |-> "none", cur |-> sStatus']
    /\ UNCHANGED <<shown, pVer, ctl, req, msg, notice, confirmed, lastReq, nkey, clicks>>

\* The server answers the request in flight.
AnswerCommon(a) ==
    /\ ctl = "inflight"
    /\ ev' = [kind |-> "answer", ans |-> a, cur |-> sStatus]
    /\ UNCHANGED <<nkey, clicks, lastReq, req>>

AnswerStored ==
    /\ AnswerCommon("stored")
    /\ req.ver = sVer /\ sVer < MaxVer
    /\ sStatus' = req.target /\ sVer' = sVer + 1
    /\ shown' = req.target /\ pVer' = sVer + 1 /\ confirmed' = req.target
    /\ ctl' = "idle" /\ msg' = "none" /\ notice' = FALSE

AnswerConflict ==
    /\ AnswerCommon("conflict")
    /\ req.ver # sVer
    /\ shown' = sStatus /\ pVer' = sVer /\ confirmed' = sStatus
    /\ ctl' = "idle" /\ msg' = "none" /\ notice' = TRUE
    /\ UNCHANGED <<sStatus, sVer>>

AnswerConflictBad ==
    /\ AnswerCommon("conflictBad")
    /\ req.ver # sVer
    /\ ctl' = "locked" /\ msg' = "reload"
    /\ UNCHANGED <<sStatus, sVer, shown, pVer, confirmed, notice>>

AnswerNotFound ==
    /\ AnswerCommon("notfound")
    /\ ctl' = "locked" /\ msg' = "reload"
    /\ UNCHANGED <<sStatus, sVer, shown, pVer, confirmed, notice>>

\* "failed": storage refused, nothing stored.
AnswerFailed ==
    /\ AnswerCommon("failed")
    /\ ctl' = "retry" /\ msg' = "savefailed"
    /\ UNCHANGED <<sStatus, sVer, shown, pVer, confirmed, notice>>

\* "lost": no response; the change may or may not have been stored (gap G10).
AnswerLostNotStored ==
    /\ AnswerCommon("lost")
    /\ ctl' = "retry" /\ msg' = "savefailed"
    /\ UNCHANGED <<sStatus, sVer, shown, pVer, confirmed, notice>>

AnswerLostStored ==
    /\ AnswerCommon("lost")
    /\ req.ver = sVer /\ sVer < MaxVer
    /\ sStatus' = req.target /\ sVer' = sVer + 1
    /\ ctl' = "retry" /\ msg' = "savefailed"
    /\ UNCHANGED <<shown, pVer, confirmed, notice>>

\* Reload shows what is stored (001 FR-009); the only way out of "locked".
Reload ==
    /\ ctl # "inflight"
    /\ shown' = sStatus /\ pVer' = sVer /\ confirmed' = sStatus
    /\ ctl' = "idle" /\ msg' = "none" /\ notice' = FALSE
    /\ ev' = [kind |-> "reload", ans |-> "none", cur |-> sStatus]
    /\ UNCHANGED <<sStatus, sVer, req, lastReq, nkey, clicks>>

Next ==
    \/ ClickFresh \/ ClickRetry
    \/ OtherChange
    \/ AnswerStored \/ AnswerConflict \/ AnswerConflictBad \/ AnswerNotFound
    \/ AnswerFailed \/ AnswerLostNotStored \/ AnswerLostStored
    \/ Reload

Spec == Init /\ [][Next]_vars

\* ----------------------------------------------------------------------
\* Invariants
\* ----------------------------------------------------------------------

\* US4.4 (001 FR-017, FR-019, FR-020): the task shows the last status System
\* returned, never one it has not confirmed (no optimistic status).
ShowsConfirmedStatus == shown = confirmed

\* US4.5, 001 FR-019: while a retry is offered, the page says saving failed.
RetryMeansSaveFailed == ctl = "retry" => msg = "savefailed"

\* US4.6, 003 FR-005: while the control is locked, no retry is offered and the message says reload.
LockedMeansReload == ctl = "locked" => msg = "reload"

\* ----------------------------------------------------------------------
\* Action properties
\* ----------------------------------------------------------------------

\* US4.5 (001 FR-019): a retry is the same change, same submission; a fresh click is new.
RetryRule ==
    [][ev'.kind = "click" =>
        IF ctl = "retry"
        THEN lastReq' = lastReq
        ELSE lastReq'.key # lastReq.key]_vars

\* US4.4: the shown status changes only when System returned one (or on reload).
ShownChangesOnlyOnConfirmation ==
    [][shown' # shown =>
        \/ (ev'.kind = "answer" /\ ev'.ans \in {"stored", "conflict"})
        \/ ev'.kind = "reload"]_vars

\* US4.7 (001 FR-018): a conflict with the task's current state shows that state and the notice.
ConflictRule ==
    [][(ev'.kind = "answer" /\ ev'.ans = "conflict") => (shown' = ev'.cur /\ notice')]_vars

\* US4.6, US1.7 (003 FR-005): "task not found" and a conflict with a malformed current task
\* keep the shown status, offer no retry, and say reload.
LockRule ==
    [][(ev'.kind = "answer" /\ ev'.ans \in {"notfound", "conflictBad"}) =>
        /\ shown' = shown /\ ctl' = "locked" /\ msg' = "reload"]_vars

\* 001 FR-019: a failed or lost change keeps the previous status and offers a retry.
FailureRule ==
    [][(ev'.kind = "answer" /\ ev'.ans \in {"failed", "lost"}) =>
        /\ shown' = shown /\ ctl' = "retry"]_vars

=============================================================================
