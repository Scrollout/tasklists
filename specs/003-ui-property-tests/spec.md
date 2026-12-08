# Feature Specification: UI Property-Based Tests

**Feature Branch**: `003-ui-property-tests`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Add fast-check property, model-based, and scheduler tests to the UI
per constitution v3.8.0 Principle III"

## Clarifications

### Session 2026-12-06

- Q: Does each planted bug that shows a generated-input test can fail stay in the repository and
  get re-checked on every CI run, or is it shown to fail once? → A: Kept and re-checked: each
  planted bug stays in the repository; gates 2–3 apply it on every run and fail if the
  generated-input test still passes with it, or if it no longer applies to the code (FR-014)
- Q: When a failed save's response body states a status that differs from the HTTP status, which
  one picks the message? → A: The HTTP status; the body's status is ignored, since RFC 9457
  §3.1.3 makes it advisory and requires it to equal the HTTP status (FR-004)

### Session 2026-12-07

- Q: When responses about the same task reach the list page out of order, should the page show
  the task from the response that arrived last, or the newest version of that task? → A: The
  newest version; a response carrying an older version than the one shown is ignored (FR-007,
  US3.3, US4.4, Edge Cases)
- Q: If a status change was stored but its response was lost, and the user clicks "try again",
  should the retry return the stored task as a success, or may it show "changed by another
  user"? → A: A success with the stored task; a retried status change is the same submission,
  extending 001 FR-015's rule to status changes as the API already does (US4.5, Edge Cases)
- Q: Which tasks must the list page show: every task in storage, or every task System has
  returned to this page? → A: Every task System returned to the page, from the latest load and
  later responses, each once, in stored order; tasks another user adds or changes appear after
  the page's next request (FR-007, US3.3)
- Q: How many status changes can be in flight at once on the list page? → A: At most one per
  task; changes to different tasks, and task additions (one per form), may be in flight at the
  same time and arrive in any order (US3.3, US4.3)
- Q: When stored "Your lists" data has invalid entries, repeated lists, and more than 50 entries,
  in what order is it cleaned up, and which copy of a repeated list is kept? → A: In stored order
  (most recent first): drop invalid entries, keep the first entry of each list, stop at 50 kept
  entries (US2.2, FR-006, Edge Cases)

In this spec, **System** means the Tasklists application together with its tests and CI checks.
**001 FR-xxx** names a requirement of feature `001-tasklists-tracer`.
A **generated-input test** states a rule for every input of a kind and tries many generated
inputs against it; when one breaks the rule, it reduces that input to the shortest one that
still breaks it.

## User Scenarios & Testing *(mandatory)*

The actor in every story is the **maintainer**: the person who reviews and merges changes.
List users see no change, except for the four responses outside the API contract that FR-002 to
FR-005 now handle.

### User Story 1 - A failed save always shows a message the user can act on (Priority: P1)

The maintainer relies on a generated-input test, not on one example per error, that every failed
save shows the user a message from the message catalog: for any HTTP status, any response body,
valid or not, and for no response at all. The story runs end to end through the tool chain: the
test runs with the same command locally and in CI, tries the same inputs on every run, and a
failure names the shortest failing response so the maintainer can reproduce it.

**Why this priority**: Every save on the 001 P1 path (create a list, add a task) and every status
change ends in this message when it fails (001 FR-003, FR-004, FR-006, FR-007, FR-013, FR-019,
FR-023, FR-024, FR-030). Today's example tests send one well-formed response per problem type;
a proxy error page or a server outside the contract sends responses no example covers, and the
code reading those responses trusts four of their fields unchecked (FR-002 to FR-005).

**Independent Test**: Run the UI tests → they pass. Plant a bug that maps one problem type to an
empty message → the test fails and names the seed and the shortest failing response. Rerun with
that seed → the same failure.

**Acceptance Scenarios**:

1. **Given** any HTTP status from 400 to 599 and any response body, **When** a save fails with
   it, **Then** the user sees a non-empty message from the message catalog
2. **Given** a save that gets no response, **When** it fails, **Then** the user sees that saving
   failed, the entered text is kept, and the user can submit again (001 FR-013)
3. **Given** status 408 or 500 to 599 with a body that names no known problem type, **When** the
   save fails, **Then** the user sees that saving failed and can submit again (001 FR-013,
   FR-019)
4. **Given** a "title too long" error whose limit is missing or is not a positive whole number,
   **When** the save fails, **Then** the message shows the field's own limit (001 FR-004,
   FR-007)
5. **Given** a "too many requests" response whose wait is missing or is not a positive whole
   number of seconds, **When** the save fails, **Then** the message asks the user to wait
   1 second (001 FR-024)
6. **Given** an error response whose body states a status that differs from the HTTP status,
   **When** the save fails, **Then** the message follows the HTTP status
7. **Given** a "changed by another user" response whose current task does not match the API
   contract, **When** a status change fails with it, **Then** the task keeps its shown status,
   no retry is offered, and the message says to reload (001 FR-018)
8. **Given** the same code, **When** the UI tests run twice, locally or in CI, **Then** both runs
   try the same inputs and report the same result
9. **Given** a generated-input test fails, **When** the run ends, **Then** the report names the
   seed and the shortest failing input, and a rerun with that seed fails the same way
10. **Given** a defect found by a generated-input test, **When** its fix is merged, **Then** the
    shortest failing input is kept as an example test
11. **Given** the UI tests run, **When** they finish, **Then** they made no network request and
    touched no real browser storage
12. **Given** a pull request, **When** CI gates 2–3 run, **Then** they run the generated-input
    tests with the same command as a local run, and gate 1 passes the new test dependency's
    license and vulnerability checks
13. **Given** the planted bugs kept in the repository, **When** CI gates 2–3 run, **Then** each
    planted bug makes its generated-input test fail; **if** a test passes with its planted bug in
    place, or a planted bug no longer applies to the code, gates 2–3 fail and name the bug

---

### User Story 2 - Remembered lists survive any stored data (Priority: P2)

The maintainer relies on a generated-input test that "Your lists" works for any value found in
the browser's storage: values written by an older version, edited by hand, cut short, or
written by another site script (001 FR-025 to FR-029).

**Why this priority**: Stored data comes from outside System and outlives every release. The
example tests try a few stored shapes; the code promises that one bad entry never disables
"Your lists".

**Independent Test**: Run the UI tests → they pass. Plant a bug that keeps a repeated list →
the test fails and names the shortest stored value that shows it.

**Acceptance Scenarios**:

1. **Given** any text stored as the remembered lists, **When** the home page opens, **Then**
   System raises no error and either shows at most 50 lists, each once, each with a valid
   address and a non-empty title, or hides "Your lists" (001 FR-026, FR-029)
2. **Given** stored entries that mix valid and invalid ones, **When** the home page opens,
   **Then** System reads them in stored order (most recent first), drops invalid entries, keeps
   only the first entry of each list, and stops at 50 kept entries
3. **Given** any remembered lists and any list, **When** the user creates or opens that list,
   **Then** it comes first, appears once, at most 50 lists remain, and the others keep their
   order (001 FR-025, FR-026)
4. **Given** browser storage that refuses reads or writes at any point, **When** the user
   creates or opens a list, **Then** creating lists, adding tasks, and changing task status keep
   working (001 FR-029)

---

### User Story 3 - Late responses never show the wrong list or lose a task (Priority: P3)

The maintainer relies on tests that deliver responses in every generated order: the list page
shows the list the user asked for last, and each task appears once, in stored order, with the
status of the newest version System returned to the page.

**Why this priority**: The list page drops stale loads, and tasks change while other saves are
in flight. Today's tests deliver responses in one order only, so a fault that needs a late
response is never tried.

**Independent Test**: Run the UI tests → they pass. Plant a bug that removes the stale-load
check → the test fails and names the shortest order of responses that shows the wrong list.

**Acceptance Scenarios**:

1. **Given** the user opens list A, then list B before A's response arrives, **When** the
   responses arrive in any order, **Then** the page shows list B and never shows list A
   (001 FR-009)
2. **Given** several loads of list pages whose responses succeed, find no list, or fail, **When**
   they arrive in any order, **Then** the page shows the outcome of the load requested last
   (001 FR-009, FR-012, FR-014)
3. **Given** a list page with tasks, **When** status changes (one per task at a time, US4.3) and
   task additions are sent and their responses arrive in any order, **Then** every task System
   returned to the page, in the latest load or a later response, shows exactly once, in stored
   order, with the status of the newest version System returned; a response carrying an older
   version than the one shown is ignored; a task another user adds or changes shows only after
   the page's next request
   (001 FR-005, FR-010, FR-016, FR-017, FR-018, FR-020)

---

### User Story 4 - Forms and task status keep their rules for any sequence of actions (Priority: P4)

The maintainer relies on model-based tests: each form that saves and each task's status control
is driven through generated sequences of user actions and responses, and after every step it
must match a small model of its rules.

**Why this priority**: These components hold state across clicks, typing, and responses. Example
tests check one short sequence each; a fault that needs a failure, a retry, and new typing in
that order is never tried.

**Independent Test**: Run the UI tests → they pass. Plant a bug that resends unchanged text as a
new submission after a failure → the test fails and names the shortest sequence that shows it.

**Acceptance Scenarios**:

1. **Given** any sequence of typing, submitting, and responses (saved, rejected, failed, or
   lost), **When** the user resubmits unchanged text after a failure, **Then** System sends it
   as the same submission; changed text, or any text after a success, is a new submission
   (001 FR-015)
2. **Given** a save in flight, **When** the user types new text and the save succeeds, **Then**
   the new text stays in the field (001 FR-005)
3. **Given** any sequence, **When** the user submits a form or changes a task's status, **Then**
   at most one save of that form, and at most one status change of that task, is in flight at a
   time; changes to different tasks and saves of different forms may overlap
4. **Given** any sequence of status clicks, retries, and responses, **When** each step ends,
   **Then** the task shows the status of the newest version System returned for it, never a
   status System has not confirmed (001 FR-017, FR-019, FR-020)
5. **Given** a failed status change, **When** the user tries again, **Then** System sends the
   same change as the same submission; if the first attempt was stored and only its response was
   lost, the retry returns the stored task as a success, never "changed by another user"
   (001 FR-015, FR-019)
6. **Given** a "task not found" response, **When** the status change fails, **Then** no retry is
   offered and the message says to reload
7. **Given** a "changed by another user" response with the task's current state, **When** the
   status change fails, **Then** the task shows that state and the "changed by another user"
   notice (001 FR-018)

---

### Edge Cases

- A response about a task arrives after a newer one (e.g. a list reload races a status change)
  → the page keeps the newer version; versions only rise (002 Key Entities) (FR-007)
- A proxy returns an HTML error page or an empty body → no problem type is found; the message
  follows the HTTP status (FR-001)
- The body's status disagrees with the HTTP status (e.g. `200` inside a `502`) → System follows
  the HTTP status; RFC 9457 §3.1.3 makes the body's status advisory only (FR-004)
- A "changed by another user" response carries a task without an ID, title, status, or version
  → System treats it as a conflict without the current task (FR-005)
- A "title too long" error carries a limit of `0`, `-1`, `1.5`, or text → the field's own limit
  is shown (FR-002)
- A "too many requests" response carries a wait of `0`, a negative, or a fraction → 1 second is
  shown (FR-003)
- Stored remembered lists hold more than 50 valid entries → the first 50 are kept (FR-006)
- Stored remembered lists repeat a list → only its first (most recent) entry is kept, and the
  repeat does not count toward the 50 (FR-006)
- A run draws a new seed each time → forbidden; every run uses a fixed seed (FR-009)
- A generated-input test finds a real defect → the defect is fixed and the shortest failing
  input stays as an example test (FR-011)
- A later change weakens a generated-input test until it no longer constrains the code → its
  planted bug passes, and gates 2–3 fail (FR-014)
- A code change moves the lines a planted bug edits → the bug no longer applies, and gates 2–3
  fail and name it until the bug is updated (FR-014)
- A status change is stored but its response is lost, and the user tries again → the retry is
  the same submission and returns the stored task, not "changed by another user" (US4.5)
- A generated-input test reaches the network or real browser storage → forbidden; responses and
  storage are simulated (FR-012)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** (Ubiquitous): System SHALL test, with generated inputs, that every failed save
  (any HTTP status from 400 to 599 with any response body, or no response) shows a non-empty
  message from the message catalog, and that status 408 or 500 to 599 with a body that names
  no known problem type, and no response, show that saving failed (001 FR-013, FR-019,
  FR-024)
- **FR-002** (Unwanted behavior): **If** an error response says a title is too long but its
  limit is missing or is not a positive whole number, **then** System SHALL show the field's own
  limit
- **FR-003** (Unwanted behavior): **If** a "too many requests" response carries no wait, or a
  wait that is not a positive whole number of seconds, **then** System SHALL ask the user to
  wait 1 second
- **FR-004** (Unwanted behavior): **If** an error response body states a status that differs
  from the HTTP status, **then** System SHALL choose the message by the HTTP status and ignore
  the body's status
- **FR-005** (Unwanted behavior): **If** a "changed by another user" response carries a current
  task that does not match the API contract, **then** System SHALL keep the shown status, offer
  no retry, and show that the user must reload
- **FR-006** (Ubiquitous): System SHALL test, with generated stored values and generated
  sequences of creating and opening lists, that "Your lists" raises no error, keeps at most 50
  lists, each once, each valid, most recent first, and that a refused storage never stops
  creating lists, adding tasks, or changing task status (001 FR-025, FR-026, FR-029)
- **FR-007** (Ubiquitous): System SHALL test, with responses delivered in every generated order,
  that the list page shows the outcome of the load requested last, and that every task System
  returned to the page, in the latest load or a later response, shows exactly once, in stored
  order, with the status of the newest version System returned, ignoring a response that carries
  an older version than the one shown (001 FR-005, FR-009, FR-010, FR-012, FR-014, FR-016,
  FR-017, FR-018, FR-020)
- **FR-008** (Ubiquitous): System SHALL test each UI form that saves, and each task's status
  control, against a model of its rules over generated sequences of user actions and responses,
  checking the model after every step (001 FR-005, FR-015, FR-017 to FR-020)
- **FR-009** (Ubiquitous): System SHALL run every generated-input test with a fixed seed, so two
  runs on the same code try the same inputs and report the same result
- **FR-010** (Unwanted behavior): **If** a generated-input test fails, **then** System SHALL
  report the seed and the shortest failing input it found
- **FR-011** (Event-driven): **When** a defect found by a generated-input test is fixed, System
  SHALL keep the shortest failing input as an example test
- **FR-012** (Ubiquitous): System SHALL run generated-input tests against simulated responses and
  simulated browser storage only, with no network request and no real server
- **FR-013** (Ubiquitous): System SHALL run the generated-input tests with the same command
  locally and in CI gates 2–3, and SHALL pass the new test dependency through the license and
  vulnerability checks of gate 1
- **FR-014** (Ubiquitous): System SHALL keep in the repository, for each generated-input test of
  FR-001 and FR-006 to FR-008, at least one planted bug that makes the test fail, and SHALL
  re-check every planted bug on every run of gates 2–3: a planted bug that the test does not
  catch, or that no longer applies to the code, fails gates 2–3 and is named

### Key Entities

- **Failed response**: what a save gets back when it fails: an HTTP status, a body (a problem
  description, other data, or nothing), or no response at all
- **Remembered list**: one entry of "Your lists" in the browser: a list address, a title, and
  when it was last created or opened
- **Model**: a small description of a component's rules (e.g. "unchanged text after a failure is
  the same submission") that a model-based test compares with the component after every step

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of failed-save kinds (each problem type, an unknown type, a body that is not a
  problem description, no response) appear among the generated inputs, with zero failures on the
  main branch
- **SC-002**: 100% of the generated-input tests in FR-001 and FR-006 to FR-008 have a planted bug
  kept in the repository; 100% of planted bugs are caught on every run of gates 2–3 (at least 4
  in total)
- **SC-003**: Two runs of the UI tests on the same commit report identical results in 100% of
  runs
- **SC-004**: The UI test run (Vitest duration) grows by at most 15 seconds over the 4.2 seconds
  measured locally on 2026-12-06 (10 files, 93 tests); the planted-bug re-check adds at most
  30 seconds to gates 2–3
- **SC-005**: List users see no change outside FR-002 to FR-005: 100% of feature 001's acceptance
  tests pass unchanged, and the shipped UI bundle grows by 0 bytes from the new test dependency

## Assumptions

- The test tool is `fast-check`, as constitution v3.8.0 Principle III requires; it is a test-only
  dependency and never ships in the UI bundle
- Scope is UI code only; server rules stay covered by proofs (Verus), property tests (`proptest`),
  and contract tests (Schemathesis)
- Counting title characters is out of scope: the only reference is the browser's own character
  segmenter, which the UI already calls, so a generated-input test would repeat the code
- Components that only render (e.g. notices, the page layout) are out of scope; component tests
  already cover them
- Each generated-input test tries a bounded number of inputs per run; the `fast-check` default is
  100
- Generated API data follows the API contract's types, from one shared generator per type
  (constitution Principle IX); invalid data is generated on purpose only where a story tests it
- No formal model change: the feature changes no domain state, transition, or concurrency rule
  (constitution Principle V)
- The branch starts from `preset-ears-requirements`, which holds the EARS spec template and
  constitution v3.8.0
