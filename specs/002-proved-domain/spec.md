# Feature Specification: Proved Domain Rules

**Feature Branch**: `002-proved-domain`

**Created**: 2026-12-05

**Status**: Draft

**Input**: User description: "Prove the domain rules of feature 001 with Verus (constitution XI):
the version, position and 100-task-limit rules (FR-010, FR-018, FR-023), and first the
stale-change decision of FR-018. Add the just verify gate 10, run TLC only when formal/ changes,
and list what can't be proved together with the tests that cover it."

## Clarifications

### Session 2026-12-05

- Q: Today real status changes decide "stale" in the database (a compare-and-set on the
  version), not in the proved rule. Where is the decision made? → A: In the proved rule. Storage
  locks the task, reads it, lets the proved rule decide, then writes; the lock goes on the
  trusted list (FR-006)
- Q: Are the planted bugs re-checked on every CI run, or shown to fail only once? → A: Every CI
  run: gate 10 applies each planted bug, kept in the repository, and requires the proof check to
  fail on it (FR-008, FR-017). Gate 10 itself follows the path filter (next answer), so the
  re-check runs on every run of gate 10
- Q: Does gate 10 run on every change, or only when relevant files change? → A: Through the path
  filter: it runs when Rust code, the Rust manifests or lockfile, the trusted facts, the planted
  bugs, CI configuration, or the task runner change, and is skipped otherwise (FR-012, FR-018)

### Session 2026-12-07

- Q: When two users change the same task from the same loaded version, and that version is the
  maximum, how many changes are stored? → A: None; US1.6 "exactly one is stored" holds only
  below the maximum, and at the maximum both are rejected (FR-003)
- Q: What are a new task's first version, the largest version a task can reach, and a new
  task's first status? → A: A new task starts open at version 1; the maximum version is
  2,147,483,647, the largest value storage holds (FR-003, Key Entities)
- Q: When a stored list is loaded, which task positions count as valid, and must a valid list
  always load? → A: Valid means at most 100 tasks with positions exactly 1, 2, ..., n in stored
  order; any other list is rejected, and every valid list loads (FR-005, US2.5)
- Q: 001 says a task switches between open and done any number of times, but FR-003 stops all
  changes at version 2,147,483,647. Where is that bound recorded? → A: In this spec, as an edge
  case: at most 2,147,483,646 switches, then every change is rejected; 001's spec stays
  unchanged (Edge Cases)

In this spec, **System** means the Tasklists application together with its build and CI checks.
**001 FR-xxx** names a requirement of feature `001-tasklists-tracer`.

## User Scenarios & Testing *(mandatory)*

The actor in every story is the **maintainer**: the person who reviews and merges changes.
List users see no change; their behavior from feature 001 stays exactly as it is.

### User Story 1 - A stale status change is proved to be rejected (Priority: P1)

The maintainer relies on a machine-checked proof, not on sampled tests, that a status change
based on an outdated version never overwrites a newer one (001 FR-018). The proof covers every
possible version and status. If any later change breaks the rule, the proof check fails and the
change cannot be merged. The story runs end to end: the proved decision is the one every real
status change uses, from the list user's click to the stored task and back to the
"changed by another user" notice.

**Why this priority**: A lost update is the most damaging fault in feature 001, and the
contract-test gate let a planted stale-write bug through (001 T174). This rule needs a proof
first.

**Independent Test**: Run the proof check on the unchanged code → it passes. Plant a bug that
accepts a stale change → the proof check fails and names 001 FR-018. Run the 001 end-to-end
stale-change test → the user still sees the current status and the notice.

**Acceptance Scenarios**:

1. **Given** the stale-change rule is stated, **When** the proof check runs on code that meets
   it, locally or in CI, with the same single command, **Then** both runs pass with zero errors
2. **Given** the stale-change rule is stated, **When** a change makes a stale status change
   succeed, **Then** the proof check fails, names the rule and 001 FR-018, and the merge is
   blocked
3. **Given** a task at version 3, **When** a status change based on version 2 arrives,
   **Then** System rejects it, leaves the task unchanged, and returns the current task
4. **Given** a task at version 3, **When** a status change based on version 3 arrives,
   **Then** System stores the requested status and the task's version becomes exactly 4
5. **Given** a task whose version is at its maximum, **When** any status change arrives,
   **Then** System rejects it and leaves the task unchanged
6. **Given** two users changed the same task from the same loaded version below the maximum,
   **When** both changes reach System, **Then** exactly one is stored and the other user sees
   the current status and the "changed by another user" notice; at the maximum, both are
   rejected (FR-003)
7. **Given** the planted stale-change bug is kept in the repository, **When** gate 10 runs,
   **Then** the proof check rejects it; **if** a change makes the proof accept it, gate 10 fails
   and names the planted bug and 001 FR-018; **if** a planted bug no longer applies to the code,
   gate 10 fails and names it
8. **Given** a pull request that touches only documentation, **When** CI runs, **Then** gate 10
   is skipped and the required check still passes; **given** a pull request that changes Rust
   code, gate 10 runs
9. **Given** the application build that ships, **When** its dependencies are listed, **Then**
   it contains no proof code and no proof library
10. **Given** the proof tool cannot be downloaded or its download does not match the pinned
    checksum, **When** gate 10 runs, **Then** gate 10 fails and never passes silently

---

### User Story 2 - Version, position, and task-limit rules are proved (Priority: P2)

The maintainer relies on proofs that versions advance by exactly one, that a new task always
takes the position task count plus one, which is the next position after the last one because
positions run 1, 2, ..., n (FR-005), and that a list never holds more than 100 tasks
(001 FR-010, FR-023).

**Why this priority**: These rules decide every task that is added and every version that is
stored. They already have unit and property tests; proofs remove the inputs those tests never
try.

**Independent Test**: Run the proof check → it passes. Plant one bug per rule (e.g. the next
position skips one, the limit admits a 101st task) → the proof check fails for each.

**Acceptance Scenarios**:

1. **Given** a list with 0 to 99 tasks, **When** a task is added, **Then** its position is the
   task count plus one, and lies between 1 and 100
2. **Given** a list with 100 tasks, **When** a task is added, **Then** System adds no task and
   reports the list as full
3. **Given** any version below the maximum, **When** it advances, **Then** the result is that
   version plus one
4. **Given** each proved rule in this story, **When** its planted bug is in place, **Then** the
   proof check fails and names the rule's requirement
5. **Given** stored data for a list with more than 100 tasks, or with positions other than
   exactly 1, 2, ..., n in stored order, **When** the list is loaded, **Then** System rejects it
   as invalid; stored data with at most 100 tasks at positions 1, 2, ..., n loads

---

### User Story 3 - What is not proved is listed with its tests (Priority: P3)

The maintainer reads one trusted list that names every part of 001 FR-010, FR-018, and FR-023
the proofs do not cover (e.g. the database lock between two writers, the browser notice), why it
cannot be proved, and the automated test that covers it.

**Why this priority**: A proof only covers what it states. Without the list, reviewers cannot
tell a proved rule from an assumed one.

**Independent Test**: Read the trusted list. Check that every entry names an existing test, and
that every named test passes in CI.

**Acceptance Scenarios**:

1. **Given** the trusted list, **When** the maintainer reads an entry, **Then** it states what
   is assumed, why it is not proved, and which test covers it
2. **Given** an entry names a test, **When** CI runs, **Then** that test exists and passes
3. **Given** a part of 001 FR-010, FR-018, or FR-023, **When** the maintainer looks it up,
   **Then** it is either proved or on the trusted list

---

### User Story 4 - The model check runs only when the model changes (Priority: P4)

The maintainer no longer waits for the design-model check (gate 4) on changes that cannot affect
it. The check still runs whenever the model, the CI configuration, or the task runner changes.

**Why this priority**: The model check never sees the code, so it cannot fail on a code change.
Running it on every change costs time and gives no signal.

**Independent Test**: Open one change that touches only code and one that touches the model.
The first skips gate 4; the second runs it.

**Acceptance Scenarios**:

1. **Given** a pull request that touches no file of the formal model, CI configuration, or task
   runner, **When** CI runs, **Then** gate 4 is skipped and the required check still passes
2. **Given** a change to the formal model, **When** CI runs, **Then** gate 4 runs and must pass
3. **Given** a change to CI configuration or the task runner, **When** CI runs, **Then** every
   gate runs, gate 4 included

---

### Edge Cases

- A status change sets the status the task already has → it is accepted and the version still
  advances by one (001 research R4); the proof states this case
- The version is at its maximum → every change is rejected; the task never wraps around to a
  lower version
- A task switches between open and done at most 2,147,483,646 times; after that, every status
  change is rejected (FR-003). This bounds 001's edge case "any number of times (FR-017,
  FR-020)"
- A list holds exactly 99 tasks → one more task is accepted at position 100; at 100 tasks, none
- Stored data claims more than 100 tasks → System rejects it as invalid when loading, as in 001
- Two writers act on the same task or list at the same moment → the database lock decides the
  order; this is on the trusted list, covered by the 001 repository concurrency tests
- The proof tool needs a newer language version than the project pins → the proof check pins its
  own version; the application build is unaffected
- The proof tool cannot be installed or crashes in CI → gate 10 fails; it never passes silently
- A change edits a rule's limit in one place only (e.g. 100 → 101 in code) → the proof check
  fails until the stated rule and the code agree
- A change weakens a stated rule until it no longer constrains the code, or marks a proved
  function as trusted → its planted bug now passes the proof check, and gate 10 fails (FR-017)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** (Ubiquitous): System SHALL hold a machine-checked proof, covering every possible
  version and status, that a status change is accepted if and only if the version it is based
  on equals the task's current version and that version is below the maximum (FR-003); a
  change based on any other version, older or newer, is rejected (001 FR-018)
- **FR-002** (Ubiquitous): System SHALL hold a machine-checked proof that an accepted status
  change stores the requested status, advances the version by exactly one, and returns the
  stored task, and that a rejected change leaves the task unchanged and returns the current
  task (001 FR-017, FR-018, FR-020)
- **FR-003** (Unwanted behavior): **If** a task's version is at its maximum (2,147,483,647),
  **then** System SHALL reject every status change to that task and leave it unchanged, and
  SHALL hold a machine-checked proof of this
- **FR-004** (Ubiquitous): System SHALL hold a machine-checked proof that a new task's position
  equals the list's task count plus one and lies between 1 and 100 (001 FR-010)
- **FR-005** (Ubiquitous): System SHALL hold a machine-checked proof that a task can be added
  only while its list holds fewer than 100 tasks, and that a stored list is accepted when
  loaded if and only if it holds at most 100 tasks whose positions are exactly 1, 2, ..., n in
  stored order; any other list (a missing, duplicate, zero, or out-of-order position, or more
  than 100 tasks) is rejected (001 FR-010, FR-023)
- **FR-006** (Ubiquitous): System SHALL make every real status change and every real task
  addition use the proved rules of FR-001 to FR-005 for its accept-or-reject decision; storage
  only locks, reads, and writes, and does not decide whether a change is stale
- **FR-007** (Unwanted behavior): **If** a change breaks any proved rule, **then** System SHALL
  fail the proof check (gate 10), name the rule and its requirement, and block the merge
- **FR-008** (Ubiquitous): System SHALL keep in the repository, for each proved rule, at least
  one planted bug that the proof check rejects, and SHALL re-check every planted bug on every
  run of gate 10
- **FR-009** (Ubiquitous): System SHALL keep one trusted list naming each part of 001 FR-010,
  FR-018, and FR-023 that is not proved, with the reason and the automated test that covers it
- **FR-010** (Unwanted behavior): **If** a test named on the trusted list is missing or fails,
  **then** System SHALL fail CI
- **FR-011** (Ubiquitous): System SHALL ship an application whose behavior is unchanged by the
  proofs and which contains no proof code
- **FR-012** (Event-driven): **When** a pull request or a push to the main branch changes Rust
  code, the Rust manifests or lockfile, the trusted facts, the planted bugs, the CI
  configuration, or the task runner, System SHALL run the proof check as gate 10, as part of the
  required check
- **FR-013** (Ubiquitous): System SHALL let the maintainer run the proof check locally with the
  same single command CI runs, and SHALL report the same result
- **FR-014** (Unwanted behavior): **If** the proof tool cannot be installed or does not finish,
  **then** System SHALL fail gate 10
- **FR-015** (Complex): **While** a pull request touches no file of the formal model, the CI
  configuration, or the task runner, **when** CI runs, System SHALL skip the model check
  (gate 4). Pushes to the main branch run every gate
- **FR-016** (Event-driven): **When** a change touches the formal model, System SHALL run the
  model check (gate 4) and require zero violations
- **FR-017** (Unwanted behavior): **If** the proof check accepts a planted bug, **then** System
  SHALL fail gate 10 and name the planted bug and the rule it targets
- **FR-018** (Complex): **While** a pull request touches none of the files listed in FR-012,
  **when** CI runs, System SHALL skip gate 10 and still let the required check pass
- **FR-019** (Unwanted behavior): **If** a planted bug no longer applies to the code, **then**
  System SHALL fail gate 10 and name the planted bug

### Key Entities

- **Task version**: a new task starts open at version 1; each accepted status change adds one,
  up to the maximum 2,147,483,647, the largest value storage holds
- **Proved rule**: a precise statement of one domain rule, attached to the code that must keep
  it; names its requirement (e.g. 001 FR-023) and at least one planted bug it rejects
- **Trusted-list entry**: one assumption the proofs rely on (e.g. the database lock, a
  third-party library); states why it is not proved and which test covers it
- **Proof check (gate 10)**: the CI gate that checks every proved rule against the code; passes
  only with zero errors

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the rules in FR-001 to FR-005 are machine-checked for every input, with
  zero proof errors on the main branch
- **SC-002**: Every proved rule rejects at least one planted bug: 100% of planted bugs are
  caught (at least 5 in total)
- **SC-003**: 100% of the parts of 001 FR-010, FR-018, and FR-023 are either proved or on the
  trusted list, and 100% of trusted-list tests exist and pass
- **SC-004**: List users see no change: 100% of feature 001's acceptance tests pass unchanged,
  and every resource budget of feature 001 still holds
- **SC-005**: Gate 10, including the planted-bug re-check, finishes within 3 minutes on a cold CI
  runner and within 2 minutes with a warm cache, and the time from push to required check grows
  by at most 2 minutes
- **SC-006**: Pull requests that touch no model, CI, or task-runner file skip the model check in
  100% of their CI runs; pull requests that touch the model run it in 100%. Gate 10 follows the
  same rule for the files listed in FR-012. Pushes to the main branch run every gate

## Assumptions

- The proof tool is Verus, as constitution Principle XI requires; a trial on 2026-12-05 proved
  4 domain functions and rejected 5 planted bugs, without changing the shipped build
- Scope is the rules of 001 FR-010, FR-018, and FR-023 and the version rules behind them.
  Other domain rules (e.g. title length, list and task identifiers) stay tested, not proved,
  and are out of scope for this feature
- The TLA+ model moves from feature 001 to the project-level `formal/` unchanged; constitution Principle V (v3.6.0) names that location
- The proof tool pins its own language version next to the project's; only the proof check
  uses it
- The database lock that orders two concurrent writers cannot be proved by the proof tool; it
  stays covered by the 001 repository tests (gate 5)
- Moving the stale decision out of the database adds one read per status change; this stays
  within the 001 latency budget (p95 ≤ 25 ms), which gate 9 checks
- The browser notice of 001 FR-018 stays covered by the 001 end-to-end tests (gate 8)
- The research notes on formal methods (NASA FRET, neurosymbolic AI) from branch
  `research-formal-methods` are part of this feature as background
