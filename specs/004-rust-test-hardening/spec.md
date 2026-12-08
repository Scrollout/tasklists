# Feature Specification: Rust Test Hardening

**Feature Branch**: `004-rust-test-hardening`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Harden the Rust test harness and close the test gaps found by
mutation testing (cargo-mutants 27.1.0 run on 2026-12-07). Scope: test code and test harness
only, for crates/api and crates/repository; no behavior change to the product."

## Clarifications

### Session 2026-12-07

- Q: Should each of the 4 missed faults stay in the repo as a planted bug that CI applies on
  every run, or is it enough to show each new test failing once against its fault during
  implementation? → A: Show once: each new test is shown failing against its fault during
  implementation, with the evidence recorded in `tasks.md`; no planted patches, no CI cost; a
  later mutation gate limited to changed code guards these tests (FR-012)
- Q: Once the test harness cleans up after itself, should the justfile's blanket removal of
  every test container be removed, narrowed to its own run, or kept? → A: Removed: the harness
  is the only cleanup, for direct and `just` runs alike (constitution IX), so no `just` run
  removes another run's containers (FR-004, FR-006)
- Q: If the container engine fails while a run cleans up its test containers, should the run
  fail, or warn and keep its test results? → A: Warn: a visible warning names the containers it
  could not remove; test results and exit code are unchanged, and the next run's cleanup
  removes the leftovers (FR-005, FR-003)
- Q: Should the `createdAt` test accept any valid RFC 3339 string for the fixed clock's time, or
  require the exact string the API produces today? → A: Any valid RFC 3339 string that denotes
  exactly the fixed clock's instant; the contract says only `format: date-time` (FR-008,
  US3.1)
- Q: How does a run's cleanup tell that another run has ended, so it removes only that run's
  containers and never those of a run in progress? → A: Each run is marked as in progress
  before it starts its first database container; the mark disappears when the run's process
  exits by any means, including a kill; cleanup removes only containers whose run has no mark
  (FR-003, FR-004; TLA+ gap G1, `AnnounceFirst`)
- Q: When a maintainer interrupts a run while a test is still starting a database container,
  what does the run do with that container before it exits? → A: It waits for every container
  creation already in progress to finish, then removes all the run's containers, then exits
  (FR-002, US1.4; TLA+ gap G2, `DrainOnInterrupt`)
- Q: If the container engine cannot be reached when a run ends, how does the warning name the
  containers left behind? → A: The run records each container as it starts it: its name before
  asking the engine, its ID when the engine returns one; the warning names each container it
  could not remove by its recorded ID, or by its name if the engine returned no ID (FR-005; TLA+
  gap G3, `TracksOwn`; names added in planning, research R4)
- Q: Must the next run remove a killed run's containers even when one appears only after that
  run cleaned up (the engine finishes a creation the killed run requested)? → A: No; the next
  run removes the killed run's containers that exist when it cleans up, and a container that
  appears later is removed by a later run (US1.5, FR-003; TLA+ trace, `NextRunRemovesKilled`)

## User Scenarios & Testing *(mandatory)*

The users of this feature are the maintainers who run the Rust test suite: by hand, through the
justfile, in CI, and under the mutation testing tool. The product's behavior does not change.

### User Story 1 - Test runs leave no database containers behind (Priority: P1)

A maintainer runs the API or repository tests directly, without the justfile. Today each test
process starts a database container and never removes it: one plain run leaves 27 (repository)
or 31 (API) containers running, and a mutation run piled up 587 before it failed. After this
feature, a run removes every container it started, however the run ends.

**Why this priority**: Leftover containers fill the machine until container creation fails.
That broke a mutation run on 2026-12-07 and blocks any later mutation gate.

**Independent Test**: Count the test containers, run each test package directly, and count
again; the counts match.

**Acceptance Scenarios**:

1. **Given** no test containers exist, **When** a maintainer runs the repository tests directly
   and they pass, **Then** no test container remains after the run ends
2. **Given** no test containers exist, **When** a maintainer runs the API tests directly and
   they pass, **Then** no test container remains after the run ends
3. **Given** no test containers exist, **When** a run ends with a failing or panicking test,
   **Then** no test container remains after the run ends
4. **Given** a run is in progress, **When** the maintainer interrupts it (e.g. Ctrl-C),
   **Then** no test container of that run remains after the run exits
   (including a container whose creation was in progress at the interrupt)
5. **Given** an earlier run was killed before it could clean up, **When** the next run ends,
   **Then** the killed run's containers that existed when the next run cleaned up are gone; a
   container that appears later is removed by a later run
6. **Given** two runs are in progress at the same time (as the mutation tool runs them),
   **When** one run ends, **Then** the other run's containers keep running and its tests are
   not disturbed

---

### User Story 2 - The repository tests pass reliably under parallel load (Priority: P2)

A maintainer runs the repository tests at the default parallelism. Today
`concurrency::concurrent_adds_from_an_empty_list_stop_at_the_limit` can fail with "storage
unavailable" while about 10 database containers start at once; a repeat run passes. After this
feature, the result depends only on the code.

**Why this priority**: A flaky test turns a real failure into noise. On 2026-12-07 it hid
whether several mutants were caught at all.

**Independent Test**: Run the repository tests 20 times in a row at the default parallelism;
every run passes.

**Acceptance Scenarios**:

1. **Given** the repository tests at the default parallelism, **When** a maintainer runs them
   20 times in a row on the development machine, **Then** all 20 runs pass
2. **Given** a test waits for a database connection, **When** the database is slow because
   other containers are starting, **Then** the test does not fail for that reason

---

### User Story 3 - Tests detect the faults mutation testing showed they miss (Priority: P2)

A maintainer changes code in a way that breaks behavior the tests do not check today. After
this feature, a test fails for each of the four faults the 2026-12-07 mutation run reported as
missed or as detected only by a hang.

**Why this priority**: Each gap lets a real fault reach a release unnoticed; each fix is small.

**Independent Test**: Apply each listed fault by hand, run the tests, and see a named test fail
by assertion; remove the fault and see the tests pass.

**Acceptance Scenarios**:

1. **Given** the clock is fixed at a known time, **When** a list is created through the API,
   **Then** a test checks that the list's `createdAt` parses as RFC 3339 and denotes exactly that
   time, so an empty, malformed, or different value fails it
2. **Given** the served files include one whose name is exactly 255 bytes long, **When** a
   client requests that file, **Then** a test checks that the file is served, so treating a
   255-byte name as too long fails it
3. **Given** the key sweep runs on its schedule with keys past their retention time, **When**
   one sweep interval passes, **Then** a test checks that those keys are deleted, so a sweep
   loop that never sweeps fails it
4. **Given** a sweep whose loop never ends, **When** the sweep test runs, **Then** the test fails
   by its own bounded wait with a message naming the sweep, not by hanging until an outside
   timeout

---

### Edge Cases

- A run is killed with no chance to clean up (e.g. SIGKILL from a timeout): its containers are
  removed when a later run ends (US1.5), never while that later run's own tests use theirs; a
  container whose creation the engine finishes after that run cleaned up waits for the next one
- Two runs share the machine: cleanup removes only containers whose run has no in-progress
  mark; a run that has started but not yet created a container is already marked (US1.6, FR-004)
- The container engine is unreachable when a run ends: the run prints a warning naming the
  containers left behind from its own record (IDs, or names where the engine returned no ID),
  not from the engine, keeps its test results, and the next run removes them (FR-005)
- A test that starts its own database (e.g. to stop it mid-test) still removes it, whatever the
  test's result
- A run started through the justfile behaves the same: the harness cleans up, and the justfile
  removes no containers of its own (FR-006)
- A file name of 255 bytes counts percent-encoded characters as their decoded bytes, as the
  existing rule does
- The sweep schedule test takes no real waiting time: time advances under the test's control
  (constitution III: no sleeps, no wall-clock reads)

## Requirements *(mandatory)*

### Functional Requirements

<!-- EARS: While <precondition(s)>, When <trigger>, System SHALL <response(s)>. Put every condition before System SHALL. If a requirement has both a state and a trigger: use Complex. -->

"System" in these requirements is the Rust test suite of the `api` and `repository` crates and
its test harness.

- **FR-001** (Event-driven): **When** a test run ends, System SHALL have removed every database
  container that run started, whether its tests passed, failed, or panicked (US1.1–US1.3)
- **FR-002** (Event-driven): **When** a maintainer interrupts a test run, System SHALL remove
  that run's database containers before the run exits, after waiting for every container
  creation in progress at the interrupt to finish (US1.4)
- **FR-003** (Event-driven): **When** a test run ends, System SHALL remove the database
  containers of earlier runs that have ended without cleaning up and that exist when it cleans
  up (US1.5)
- **FR-004** (State-driven): **While** another test run is in progress, System SHALL NOT remove
  or stop that run's database containers (US1.6); a run is in progress while it carries its
  in-progress mark (see Key Entities: Test run)
- **FR-005** (Unwanted behavior): **If** the container engine refuses or fails a cleanup, **then**
  System SHALL print a visible warning naming the containers it could not remove, each by the
  ID the run recorded, or by the name it recorded before creation if the engine returned no ID,
  and SHALL leave the test results and the run's exit code unchanged
- **FR-006** (Ubiquitous): System SHALL clean up test containers through the test harness
  alone, so a run started directly and a run started through the justfile give the same
  result; the justfile SHALL NOT remove test containers itself
- **FR-007** (Unwanted behavior): **If** a database connection is slow to become available
  because other containers are starting, **then** System SHALL keep waiting for it instead of
  failing the test, up to a bound stated in the plan (US2)
- **FR-008** (Ubiquitous): System SHALL test that a created list's `createdAt` parses as RFC 3339
  and denotes exactly the injected clock's instant; any valid RFC 3339 rendering of that
  instant passes (US3.1)
- **FR-009** (Ubiquitous): System SHALL test that a file whose name is exactly 255 bytes long is
  served, and keep the existing test that a longer name falls back like any unknown path
  (US3.2)
- **FR-010** (Ubiquitous): System SHALL test that the scheduled key sweep deletes keys past their
  retention time after each sweep interval, with time advanced by the test, not waited for
  (US3.3)
- **FR-011** (Unwanted behavior): **If** a sweep under test does not finish within a bound stated
  in the plan, **then** System SHALL fail the test with a message naming the sweep (US3.4)
- **FR-012** (Ubiquitous): System SHALL show each new test of FR-008 to FR-011 failing against
  the fault it targets before the test is accepted, once, during implementation, with the
  failing output recorded in `tasks.md`; the faults are not kept as planted patches
  (constitution III: tests fail first)

### Key Entities

- **Test run**: one invocation of the test runner over one or more test packages; it starts and
  owns database containers. It carries an in-progress mark from before it starts its first
  database container until its process exits by any means, including a kill (SIGKILL); a run
  with no mark has ended
- **Test container**: a database container a test run starts, labeled as a test container of
  its package (`tasklists.test=api` or `tasklists.test=repository`) and attributable to its run;
  the run records its name before creating it and its ID when the engine returns one
- **Missed fault**: a change to product code that the 2026-12-07 mutation run reported as not
  detected or detected only by a timeout; four are in scope (US3)

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After each of 5 direct runs of each test package, 0 test containers remain (today:
  27 and 31 per run)
- **SC-002**: A full mutation run over the `api` and `repository` packages finishes with no
  container-engine failure, and 0 test containers remain after it ends (today: 587 piled up
  and container creation failed)
- **SC-003**: 20 consecutive runs of the repository tests at the default parallelism pass, 20
  out of 20
- **SC-004**: A mutation run over the four targeted code locations reports 0 missed and 0
  timed-out faults (today: 3 missed and 1 timeout, plus 1 missed in the sweep schedule)
  - Functions that Verus proves in gate 10 are not mutated: the proof covers them (owner
    decision 2026-12-08, research R16). Since spec 005 this covers the path check in
    `static_files.rs` (`unreadable` and its helpers); `just verify` rejects its planted bugs.
- **SC-005**: In one direct run of each package, measured back to back with the old harness
  (commit 67e807d), warm build, same machine, load below 2.0:
  - The sum of the times the test binaries report grows by at most 10%
  - The time outside the test binaries grows by at most 0.5 s per test process that starts a
    container (removal at exit, which the old harness did not do; measured 2026-12-07:
    0.22 s per process for API, 0.31 s for repository)
- **SC-006**: 100% of the product's existing tests still pass unchanged, and no product source
  file outside test code changes behavior

## Assumptions

- A run's cleanup is done by each of its test processes: each process removes its own
  containers and those of ended processes (plan research R2). "Test run" in the FRs is met when
  all of a run's processes have ended
- Scope is test code and test harness of `crates/api` and `crates/repository`, and the shared
  test-support crate `testkit`; product code changes only if a test cannot be written
  otherwise, and then without a behavior change
- "Default parallelism" is the test runner's default on the development machine (8 cores,
  Ubuntu 26.04 under WSL2, rootless Docker), the machine of the 2026-12-07 measurements
- The four missed faults and all counts come from the 2026-12-07 mutation run outputs
  (`target/mutants-api`, `target/mutants-sweeper-targeted`); they are the baseline for SC-002 and
  SC-004
- A run killed with no chance to run code (SIGKILL) cannot clean up itself; FR-003 covers it on
  the next run
- A mutation gate in CI is out of scope (possible later, limited to changed code)
- The cleanup design of US1 (FR-001 to FR-005) is modeled in `formal/TestContainerCleanup.tla`;
  after a change to these FRs, update the model and rerun `just tlc`. FR-006 is not an
  interleaving; SC-001 checks it (runs without the justfile leave no containers)
