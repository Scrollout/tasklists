---

description: "Task list for feature 004-rust-test-hardening"
---

# Tasks: Rust Test Hardening

**Input**: Design documents from `/specs/004-rust-test-hardening/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [quickstart.md](quickstart.md)

**Tests**: Required; this feature is tests.
- Constitution III: each test task comes before the code it covers and MUST fail first. Run it,
  confirm it fails for the stated reason, then write the code.
- FR-012: each US3 test is shown failing once against its fault, applied by hand
  ([data-model.md](data-model.md#faults-for-fr-012-applied-by-hand-once-not-kept)). The failing
  output goes into the `Failing output:` line of that task. Faults are never committed or kept
  as patches.
- Model work is done: `formal/TestContainerCleanup.tla` passes `just tlc`. No task changes the
  model unless it changes behavior the model encodes (then update the model and re-run
  `just tlc`). CP-1 to CP-4 ([data-model.md](data-model.md#model-properties--fr--rust-property-test-principle-v))
  are property tests (T009); T041 re-runs `just tlc`.

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US3)

## Path Conventions

- **Cleanup code and its tests**: `crates/testkit/` (layout: [plan.md](plan.md#source-code-repository-root)).
- **Harnesses**: `crates/api/tests/common/mod.rs`, `crates/repository/tests/common/mod.rs`.
- Start each shell with `export PATH="$HOME/.cargo/bin:$PATH"` and
  `export DOCKER_HOST=unix:///run/user/1000/docker.sock`.
- Count test containers: `docker ps -aq --filter label=tasklists.test | wc -l` (expect `0`
  before each check; remove leftovers by hand before the first run of this feature).
- **Naming**: name tests after their scenario (`us1_01_…`, `us3_02_…`); names are in
  [data-model.md](data-model.md#scenarios-edge-cases-frs--tests).
- **No sleeps, no wall-clock reads** in tests (Principle III). **No Python.** Give every number
  in a test a name.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The `containers` feature of `testkit`, so later tasks compile.

- [X] T001 Edit `crates/testkit/Cargo.toml` and `crates/testkit/src/lib.rs`: replace `[lints] workspace = true` with own `[lints.rust]` and `[lints.clippy]` tables that copy the workspace lints with `unsafe_code = "deny"` (cargo cannot combine `workspace = true` with overrides; constitution v3.10.0), and change `#![forbid(unsafe_code)]` to `#![deny(unsafe_code)]` in `lib.rs`; add cargo feature `containers` with optional dependencies `bollard` 0.20.2, `signal-hook` 0.3, `libc` 0.2, `tokio`, and the testcontainers crates the start wrapper wraps (R6); add `[[bin]] container-child` (`src/bin/container-child.rs`, `required-features = ["containers"]`); add `#[cfg(feature = "containers")] pub mod containers;` to `lib.rs`. Create `crates/testkit/src/containers/mod.rs` as an empty module. Update `Cargo.lock`. Do not enable the feature in `domain` or `features` (Principle IV).
  Note (T003, cargo-machete): `bollard`, `tokio`, `testcontainers`, `testcontainers-modules` were added in T004/T005, `libc` in T012, `signal-hook` in T015, where each is first used. `containers = []` until then.
- [X] T002 [P] Enable `testkit` feature `containers` in the `[dev-dependencies]` of `crates/repository/Cargo.toml:25` and `crates/api/Cargo.toml:43`.
- [X] T003 Run `just lint`: cargo-machete, `deny.toml` licenses (`signal-hook`, `bollard`), clippy, and Semgrep accept the new dependencies. If a license is missing: edit `deny.toml` and `trivy.yaml` together (AGENTS.md).
  Note: `just lint` stops at `cargo deny check` (advisories: RUSTSEC for `serde_json` RawValue, also without this change; licenses, bans, and sources pass). The rest was run one by one and passes: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo machete`, `just semgrep`, `just repo-checks`, `scripts/check-layers.sh`, `check-sql-location.sh`, `just rust-line-length`. Not run: sqlfluff, spectral, hadolint, UI lint, squawk, actionlint, zizmor, shellcheck, trivy, gitleaks, commitlint.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: What US1 needs before any story test can run: the engine seam and a start wrapper
that behaves like today's harness (starts and labels, never cleans up).

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Create `crates/testkit/src/containers/engine.rs`: trait `Engine` (list containers by label, remove container by name or ID; a name the engine does not know counts as removed, R4), the `bollard` implementation, and the in-memory fake with scripted failures for list and remove (R6).
- [X] T005 Create the start wrapper in `crates/testkit/src/containers/mod.rs`: starts a Postgres container with `POSTGRES_TAG` and the package label `tasklists.test=<api|repository>` taken from the caller (today `crates/api/tests/common/mod.rs:24` and `crates/repository/tests/common/mod.rs:24`), returns the `ContainerAsync`. It adds no cleanup yet; leaking is the behavior US1 tests fail on.

**Checkpoint**: `cargo build -p testkit --features containers` passes.

---

## Phase 3: User Story 1 - Test runs leave no database containers behind (Priority: P1) 🎯 MVP

**Goal**: Every test process removes the containers it started, however it ends, and removes
those of ended processes; it never touches a process still running.

**Independent Test**: [quickstart.md](quickstart.md) Q1 and Q2: count test containers, run each
package directly, count again; the counts match.

### Tests for User Story 1 (write first, MUST fail first)

- [X] T006 [US1] Create `crates/testkit/src/bin/container-child.rs`: a child process that starts one container through the wrapper of T005 and then, by its first argument, ends normally, panics, waits for a signal, starts an extra isolated container (edge "a test that starts its own database"), or exits with a given code while its cleanup uses a fake engine that fails every call (the engine seam of T004). It prints one line to stdout before it asks the engine to create a container, so a test can interrupt during creation.
- [X] T007 [US1] Create `crates/testkit/tests/containers.rs` with `us1_01_passing_run_leaves_no_container` and `us1_03_failing_run_leaves_no_container_and_keeps_exit_code`: run the child, wait for it to exit, assert 0 containers with the child's owner label remain and that the exit code is the child's own (FR-001, FR-005 exit code).
- [X] T008 [US1] In `crates/testkit/tests/containers.rs` add `us1_04_interrupt_during_creation_removes_all` (send SIGINT with `std::process::Command::new("kill").args(["-INT", &pid])` after the child's creation line; assert the child exits and none of its containers remain; wait on the child's exit, not on time; the exact interleaving of interrupt and creation is checked by CP-2 against the fake engine, T009), `us1_05_next_run_removes_killed_runs_containers` (SIGKILL one child with `Child::kill`, run a second to its end, assert the killed child's existing containers are gone), `us1_06_other_runs_containers_keep_running` (a second child ends while the first runs; assert the first's containers are still running), `edge_isolated_database_removed`, and `edge_engine_failure_keeps_exit_code_and_warns` (the child exits with a given code and a failing engine: assert the exit code is that code and stderr names each recorded container, FR-005).
- [X] T009 [P] [US1] Create `crates/testkit/tests/containers_properties.rs`: proptest properties CP-1 `NeverRemoveInProgress`, CP-2 `OwnContainersGone`, CP-3 `NextRunRemovesKilled`, CP-4 `LeftoverRemoved` ([data-model.md](data-model.md#model-properties--fr--rust-property-test-principle-v)). Use the fake engine of T004, a temporary lock directory, several owners per test process (R6), and a fixed seed named as a constant. Generate: start, create, interrupt, kill, cleanup, engine failure.
- [X] T010 [P] [US1] Create `crates/testkit/src/containers/cleanup.rs` with the unit test `edge_engine_failure_warns_with_recorded_ids` first (fake engine fails the listing and the removals): assert the warning names each container by its recorded ID, else its recorded name (FR-005, `RecordedContainer.id`, `RecordedContainer.name`). The exit code part of FR-005 is tested in a child process (T008).
- [X] T011 [US1] Run `cargo test -p testkit --features containers`. Confirm each test fails for the stated reason (leaked containers, missing owner, missing cleanup), not for a typo. Record the failing test names below.
  Failing output: run before T012–T015, per target. `--test containers`: 5 of 7 failed for leaked containers (`us1_01`, `us1_03`, `us1_05`, `edge_isolated_database_removed`: `containers left behind`; `edge_engine_failure_keeps_exit_code_and_warns`: `the warning does not name <id>`); `us1_04` and `us1_06` passed (see note). `--test containers_properties`: `error[E0432]: unresolved imports testkit::containers::Creation, Owner, Report` (no owner yet). `--lib`: `error[E0432]: unresolved imports super::Recorded, super::run` (no cleanup yet). Note: `us1_04` passes before the code because a child killed by SIGINT before its creation request leaves nothing; `us1_06` guards against over-eager cleanup, which does not exist yet; CP-1 and CP-2 cover both interleavings. Mutations of the finished code (cleanup takes every owner; cleanup removes nothing) make `cp_1_to_cp_4_hold_on_random_interleavings` fail.

### Implementation for User Story 1

- [X] T012 [US1] Prove R5 first. In `crates/testkit/src/containers/mod.rs` register an `atexit` handler (`libc`; the single `unsafe` function, `#[allow(unsafe_code)]` with a `// SAFETY:` comment, constitution v3.10.0) that runs the Docker removal of the process's containers on a new thread with its own current-thread Tokio runtime ([research.md](research.md) R5). Use it from `start_container` in `crates/repository/tests/common/mod.rs:66-73` and `shared` (`:84`). Run `cargo test -p repository` and `cargo nextest run -p repository`, each followed by the container count. If the count is `0` after both: continue. If not, or if the handler hangs or panics: STOP. Report to the owner; R5 needs a new decision (e.g. a `harness = false` teardown) and the later tasks wait.
  Failing output: before the handler, 27 and 31 containers remained after one `cargo nextest run` of each package (research R1). With the handler (`cargo test -p repository` and `cargo nextest run -p repository`, each followed by the count): `0` and `0`. No hang, no panic. R5 holds; continued.
- [X] T013 [US1] Create `crates/testkit/src/containers/mark.rs`: the lock-file mark per [research.md](research.md) R3 and [data-model.md](data-model.md#lock-file): `Owner.token` (UUID v4, fresh per attempt), `Owner.lock_file` (std `File::lock`/`try_lock`, `LOCK_EX`, held to exit; no `libc` flock), lock dir `$XDG_RUNTIME_DIR/tasklists-test-locks` else `/tmp/tasklists-test-locks-<uid>`; create, lock, then check the path still names the locked inode, else start over with a new token. Make sure that child processes do not get the lock file: the std docs say nothing about `O_CLOEXEC`, so add a test that a child process does not inherit the lock; if it fails: STOP and report.
- [X] T014 [US1] Complete `crates/testkit/src/containers/cleanup.rs`: remove the process's recorded containers; list containers labeled `tasklists.test`; keep own and those whose owner's lock is ended; delete ended lock files; if the listing fails, remove the recorded containers; print the FR-005 warning on stderr (`Lock file.Ended`, Owner states in [data-model.md](data-model.md#owner-states)). Task is done when T010 and the CP properties CP-1 to CP-4 of T009 pass.
- [X] T015 [US1] Complete `crates/testkit/src/containers/mod.rs`: create the owner lazily on the first container request (`Owner`), wait for mark `ok` before the first creation, name each container `tasklists-test-<token>-<n>` and record it before creation, record the ID after, label `tasklists.test.owner=<token>` (`RecordedContainer.name`, `RecordedContainer.id`, `RecordedContainer.labels`), count `Owner.in_flight` under a mutex and condition variable. Add the `signal-hook` thread for SIGINT and SIGTERM: set `Owner.closing`, wait on the condition variable until `in_flight` is 0 (no sleeps), run the cleanup, then end with `emulate_default_handler` (FR-002).
- [X] T016 [US1] Run `cargo test -p testkit --features containers`: T007 and T008 tests pass; run the same under `cargo nextest run -p testkit --features containers`. Then measure the time of one direct run of each package, as in Q5 (SC-005: API at most 30.5 s, repository at most 46.0 s). If a run is slower: stop and report before US2 and US3.
  Time: old (HEAD 67e807d) and new harness measured back to back on 2026-12-07, warm build, one direct `cargo test -p <package>`, load 1.1 to 2.7, compose stack running; first cold run dropped. Old: API 27.4, 28.0 s; repository 42.6, 41.0 s → new baseline API 27.7 s, repository 41.8 s; SC-005 limits API 30.5 s, repository 46.0 s. New: API 29.0, 28.9 s (+4.5 %); repository 43.7, 45.8 s (+7.1 %): pass. The earlier 29 s and 31 s baseline did not reproduce on this machine. All 12 testkit tests pass under `cargo test` and `cargo nextest`. Intermittent `address already in use` at container start in some runs: owner decision 2026-12-07, a port conflict with another Docker container or process on the host, not a harness defect; no retry added. Superseded by T043 (R12): the conflict broke 4 of 11 Phase 6 runs.
- [X] T017 [P] [US1] Switch `crates/api/tests/common/mod.rs` to the wrapper: `start_postgres` (`:54-68`) and `shared_database_url` (`:83-95`), with the package label `api`. Remove the now unused label constant only if nothing else reads it.
- [X] T018 [P] [US1] Switch `crates/repository/tests/common/mod.rs` to the wrapper for the shared container (`:84`) and `start_container` (`:66-73`, also used by `IsolatedDb`), with the package label `repository`. Drop the temporary use from T012 in favor of the final wrapper.
- [X] T019 [US1] Edit `justfile`: remove the traps at `:208` (`test`), `:238` (`test-repo`), and `:343` (`sonar`); keep the `docker rm` traps for the named sqlx-prepare containers at `:181` and `:195` (FR-006). Extend `test-repo` to run `cargo test -p testkit --features containers`, so the cleanup tests run in CI gate 5. Add a gate 5 line to the CI section of `AGENTS.md`: "Gate 5 (`test-repo`) runs `just test-repo`: the repository tests and the testkit cleanup tests (`--features containers`)".
- [X] T020 [US1] Run quickstart Q1 once per package and runner, and Q2 (interrupt, kill, next run): the count is `0` after every run, and after Q2's last step.
  Result: Q1 (one run each): `cargo nextest run -p repository`, `cargo nextest run -p api`, `cargo test -p repository`, `cargo test -p api`: count `0` after each, all tests passed. Q2: Ctrl-C (SIGINT to the process group) during `cargo nextest run -p api`: count `0`; `kill -KILL` of the test processes: 8 containers and 8 lock files remained; then `cargo nextest run -p repository`: count `0`, lock files `0`.

**Checkpoint**: US1 is complete; the container pile-up is gone. This is the MVP.

---

## Phase 4: User Story 2 - The repository tests pass reliably under parallel load (Priority: P2)

**Goal**: The result of the repository tests depends only on the code.

**Independent Test**: Quickstart Q4: 20 consecutive runs pass.

### Tests for User Story 2

- [X] T021 [US2] Capture the cause first (R7). Run `cargo nextest run -p repository` in a loop until `concurrency::concurrent_adds_from_an_empty_list_stop_at_the_limit` fails (up to 20 runs; `RUST_LOG=error`), and record the `storage_unavailable` error log from `crates/repository/src/pg_task_list_repository.rs:30-34` below. If no run fails: record that and apply the fix anyway; the bound is stated in the plan.
  Cause: not captured. 20 of 20 runs of `cargo nextest run -p repository` passed this test (2026-12-07; a temporary ERROR-level `tracing_subscriber` in the test printed the log, reverted after; `cargo test -p api` ran beside runs 1–6). Run 6 failed in another test: `sweeper_deletes_only_expired_keys_in_batches`, container start `address already in use` (host port conflict, see T016). Fix applied anyway (T023).
- [X] T022 [US2] In `crates/repository/tests/concurrency.rs` add `us2_02_shared_pool_waits_test_db_wait`: assert the shared pool's acquire wait equals `TEST_DB_WAIT` (30 s), without waiting for it (no sleeps), and that isolated pools keep `ACQUIRE_TIMEOUT`. The 20-run check (T039, SC-003) covers the real wait; this test pins the configured bound without waiting. Run it: it fails because `TEST_DB_WAIT` does not exist.
  Failing output: before T023, `cargo test -p repository --test concurrency us2_02`: `` error[E0432]: unresolved imports `common::TEST_DB_WAIT`, `common::isolated_settings` ``. After T023: passes.

### Implementation for User Story 2

- [X] T023 [US2] In `crates/repository/tests/common/mod.rs` add `TEST_DB_WAIT` = 30 s; give the shared pool (`migrated` at `:76-80` via `shared`) acquire and statement timeouts of `TEST_DB_WAIT`. Pools of `IsolatedDb` keep `ACQUIRE_TIMEOUT` (`storage_failure.rs:32` waits `ACQUIRE_TIMEOUT + MARGIN`). Product defaults stay unchanged. T022 passes.
- [X] T024 [US2] If T021 shows CPU starvation under nextest as the cause: add a nextest test group in the nextest config. Otherwise skip and record "not needed" here (R7).
  Result: not needed. T021 captured no cause, so CPU starvation under nextest is not shown (R7).

**Checkpoint**: US2 holds; Q4 runs in Phase 6.

---

## Phase 5: User Story 3 - Tests detect the faults mutation testing showed they miss (Priority: P2)

**Goal**: One named test fails for each of the four faults.

**Independent Test**: Apply each fault by hand ([data-model.md](data-model.md#faults-for-fr-012-applied-by-hand-once-not-kept)); the named test fails by assertion; remove the fault; the tests pass.

### Setup for User Story 3

- [X] T025 [P] [US3] Add feature `parsing` to the `time` dev-dependency of `crates/api/Cargo.toml` (the `time` dependency is at `:26`; R11).
- [X] T026 [P] [US3] Add tokio feature `test-util` to the `[dev-dependencies]` of `crates/repository/Cargo.toml:26` (R8).

### Tests for User Story 3

- [X] T027 [P] [US3] In `crates/api/tests/lists_http.rs` add `us3_01_created_at_is_the_injected_instant`: create a list with the fixed clock from `Injected`, parse `createdAt` with `time::OffsetDateTime::parse(…, &Rfc3339)`, assert it equals the clock's instant; any valid RFC 3339 rendering passes (FR-008). Today's `lists_http.rs:48` only checks `is_string()`.
- [X] T028 [US3] FR-012 for `us3_01`: change `rfc3339` in `crates/api/src/dto.rs:90` to return `""`, run `cargo test -p api --test lists_http us3_01`, then `"xyzzy"`, run again; record both failing outputs; restore the file with `git checkout -- crates/api/src/dto.rs`.
  Failing output: `""`: `createdAt "" is not RFC 3339: the 'year' component could not be parsed`; `"xyzzy"`: `createdAt "xyzzy" is not RFC 3339: the 'year' component could not be parsed`. File restored; the test passes.
- [X] T029 [P] [US3] In `crates/api/tests/static_files.rs` add `us3_02_a_255_byte_file_name_is_served`: write a file whose name is exactly 255 bytes into the test's static directory, request it, assert 200 and the file's content, not the SPA fallback (FR-009). Request it again with its last byte percent-encoded (`%61` for `a`): the decoded name is 255 bytes, so it is served too (edge case on percent-encoding). Keep `paths_the_file_system_rejects_fall_back_like_any_unknown_path` (`:135`) as is.
- [X] T030 [US3] FR-012 for `us3_02`: change `>` to `>=` at `crates/api/src/static_files.rs:56`, run `cargo test -p api --test static_files us3_02`, record the failing output, restore with `git checkout -- crates/api/src/static_files.rs`.
  Failing output: `` assertion `left == right` failed: 255 bytes ``, left `"<!doctype html><title>app</title>"` (the SPA fallback), right `"a file with the longest name"`. File restored; the test passes.
- [X] T031 [US3] Create `crates/repository/tests/sweeper_schedule.rs` with `us3_03_each_interval_sweeps_expired_keys`: a paused current-thread runtime; a job that runs the real `sweep_expired` through `spawn_blocking` on the shared runtime that owns the pool, reports each finished sweep on a channel; seed keys past retention; after each `tokio::time::advance(interval)` assert the keys are deleted (FR-010, R8). No sleeps. Call `sweeper::run(interval, job)`: today's `run(db, clock, settings)` takes no job, so the file fails to compile; record that.
  Failing output: `error[E0061]: this function takes 3 arguments but 2 arguments were supplied` at both `sweeper::run` calls. After T033: both tests pass under `cargo test` and `cargo nextest`.
- [X] T032 [US3] In `crates/repository/tests/sweeper_schedule.rs` add `us3_04_a_hung_sweep_fails_by_its_bound`: wrap the real `sweep_expired` in `tokio::time::timeout(SWEEP_BOUND, …)` on the unpaused shared runtime; on expiry panic with "idempotency sweep did not finish within 30s". `SWEEP_BOUND` = 30 s, a named constant (FR-011, R9). Use the same job as T031.
- [X] T033 [US3] Change `sweeper::run` in `crates/repository/src/sweeper.rs` (the `run` at the end of the file) to `run(interval, job)` with today's body (`interval`, `MissedTickBehavior::Delay`, `tick`, job), and its caller at `crates/api/src/server.rs:119` to pass a job that calls `sweep_expired` with the same arguments as today (R8). No behavior change (SC-006); the existing `crates/api/tests/shutdown.rs` and `crates/api/tests/upkeep.rs` guard it. Run `cargo test -p api -p repository`: T031 and T032 compile and pass.
- [X] T034 [US3] FR-012 for `us3_03`: replace the body of `sweeper::run` with `()`, run `cargo test -p repository --test sweeper_schedule us3_03`, record the failing output, restore with `git checkout -- crates/repository/src/sweeper.rs`.
  Failing output: `sweeper::run stopped before the next sweep` (the job is dropped, so the report channel closes). Restored from a copy of the T033 file: `git checkout` would also drop the uncommitted T033 change.
- [X] T035 [US3] FR-012 for `us3_04`: change `<` to `>` at `crates/repository/src/sweeper.rs:66`, run `cargo test -p repository --test sweeper_schedule us3_04`, confirm the failure carries the sweep message and arrives after `SWEEP_BOUND`, not from an outside timeout; record the output; restore with `git checkout -- crates/repository/src/sweeper.rs`.
  Failing output: fault at `sweeper.rs:64` (line 66 before T033 removed the `Arc` import): `idempotency sweep did not finish within 30s`, raised by the test's `SWEEP_BOUND` timeout; `finished in 32.30s`, no outside timeout. Restored from the T033 copy.

**Checkpoint**: US3 holds; Q3 runs in Phase 6.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: The quickstart checks and the final gates.

- [X] T043 Retry a test container start when Docker reports the host port it picked as in use ([research.md](research.md) R12): `crates/testkit/src/containers/start.rs`, used by `start_postgres` when Docker picks the port; at most `START_ATTEMPTS` (3) attempts; other errors and caller-chosen ports get one attempt. Unit tests first: `edge_host_port_in_use_starts_on_a_later_attempt`, `edge_host_port_in_use_stops_after_start_attempts`, `edge_other_start_errors_are_not_retried`.
  Failing output: before the code, `cargo test -p testkit --features containers --lib start`: `` error[E0432]: unresolved imports `super::START_ATTEMPTS`, `super::retry_on_port_conflict` ``. After: 7 of 7 lib tests pass; all testkit tests pass; count `0`.
- [X] T044 Wait for a removal another cleanup has in progress ([research.md](research.md) R13): `DockerEngine::remove` in `crates/testkit/src/containers/engine.rs`; on `409` "already in progress", wait with Docker's `removed` condition, at most `REMOVAL_WAIT` (30 s). Test first: `edge_two_removals_of_one_container_both_succeed` in `crates/testkit/tests/containers.rs`.
  Failing output: before the code, 3 of 3 runs: `` a removal failed: [Err(EngineError("cannot remove 63af5550…: Docker responded with status code 409: removal of container 63af5550… is already in progress")), Ok(())] ``. After: 5 of 5 pass.
- [X] T045 Run T038 on GitHub CI ([research.md](research.md) R14): `just mutants-api-repo k/n` (one shard), `just mutants-api-repo-check n`, `scripts/check-mutants-api-repo.sh`, `.github/workflows/mutants.yml` (8 shards; label `mutants` or `workflow_dispatch`). Test first: `ui/tests/repo/mutants-check.test.ts`.
  Failing output: before the script, 6 of 6 tests failed (`` AssertionError: bash: …/scripts/check-mutants-api-repo.sh: No such file or directory: expected 127 to be +0 ``; the others: `expected 127 to be 1`). After: 6 of 6 pass; `actionlint`, `zizmor` (no findings), ShellCheck pass; shards 0/8 to 7/8 list 234 mutants in all.
  Job summary (owner request): the check also writes a Markdown summary to `$GITHUB_STEP_SUMMARY` (totals, SC-002 and SC-004 results, missed mutants by section). Test first: `the_job_summary_shows_totals_results_and_missed_mutants` failed (`` expected '' to contain '| 1 | 1 | 0 | 0 |' ``); after: 8 of 8 pass.
- [X] T046 Move `a_child_process_does_not_inherit_the_lock` to its own test binary `crates/testkit/tests/mark_child.rs` ([research.md](research.md) R15): no library unit test starts a child process.
  Failing output: CI run 47930127559, gate 5: `a_held_lock_file_is_alive_and_a_released_one_is_ended` panicked with "a released lock must count as ended". Local loop of the `mark` unit tests before the move: 319 of 2000 runs failed (0 of 2000 without the child-process test, 0 of 2000 with one thread). After: 0 of 2000; all library tests 0 of 300.
- [X] T047 Hangs and runaway memory under a mutant ([research.md](research.md) R16): nextest profile `mutants` in `.config/nextest.toml` (`slow-timeout = { period = "60s", terminate-after = 2 }`), selected by `NEXTEST_PROFILE=mutants` in `just mutants-api-repo`; `.cargo/mutants.toml` skips the six Verus-proved functions of `static_files.rs` (owner decision 2026-12-08: option 1; SC-004 note).
  Failing output: Mutants run 47929017645: `sweeper.rs:64:20` `<` → `>` and `static_files.rs:72:23` `+=` → `*=` timed out; shard 5 lost its runner. Locally, the mutant `static_files.rs:76:23` `+=` → `*=` under a 2 GiB limit: 774 MB RSS in 3 s, then `memory allocation of 167772160 bytes failed`. Cold build of the api and repository tests under 6 GiB: pass (70 s). A per-process `ulimit -v` of 6 GiB was tried and dropped: with `static_files.rs:187` `+=` → `*=`, 8 tests at once ran the 15 GB machine out of memory (the run was stopped).
  Result (2026-12-08, local, `NEXTEST_PROFILE=mutants`): `sweeper.rs:64:20` `<` → `>` caught in 216 s: `us3_03` and `us3_04` failed at 35 s, nextest ended `sweeper_deletes_only_expired_keys_in_batches` at 120 s (`TIMEOUT`), "35 tests run: 32 passed, 2 failed, 1 timed out"; count `0`. With the exclusion, `api` + `repository` have 212 mutants (245 before), `domain` still 85.
- [X] T048 Run the two sweep tests of `crates/repository/tests/sweeper_schedule.rs` one at a time under `cargo test` (static lock `ONE_SWEEP_TEST`; [research.md](research.md) R17).
  Failing output: CI run 47952993992, gate 5: `` sweep 0 left expired keys `` (left 5, right 0) in `us3_03`. Reproduced in PostgreSQL: a batch delete waiting on rows another session deletes returns 0 rows. After: 20 of 20 runs of the binary pass, nextest 2 of 2, `just test-repo` 51 passed, count `0`.

- [X] T036 Q1 (SC-001, FR-006): run each of `cargo nextest run -p repository`, `cargo nextest run -p api`, `cargo test -p repository`, `cargo test -p api` 5 times without `just`; count after each run: `0`.
  Result (2026-12-07, with T043): 20 of 20 runs pass (5 per command); count `0` after each. An earlier attempt before T043 failed 4 of 11 runs at container start (R12).
- [X] T037 Q2 (US1.4, US1.5), as in T020, on the final code: Ctrl-C a running `cargo nextest run -p api` and count `0`; make sure that no other test run is active, then kill the test processes with `pkill -KILL -f target/debug/deps/`, see containers remain, run `cargo nextest run -p repository`, count `0`.
  Result (2026-12-07, 12d34bb): Ctrl-C (SIGINT to the nextest process group) during `cargo nextest run -p api` with 8 containers running: 71 of 93 tests ran, then count `0`. SIGKILL of the nextest runner and the test processes: 7 containers and 7 lock files remained; then `cargo nextest run -p repository`: 35 of 35 pass, count `0`, lock files `0`.
- [X] T038 Q3 (SC-002, SC-004): run the mutation run over `api` and `repository` (T045: workflow `mutants.yml`, or `just mutants-api-repo` per shard): no container-engine failure, count `0` after each shard, and 0 missed, 0 timed out in `crates/api/src/dto.rs`, `crates/api/src/static_files.rs`, `crates/repository/src/sweeper.rs` (`just mutants-api-repo-check`).
  Result (2026-12-08, Mutants run 47949106279 on `ab2f555`, 8 shards, 16 min): all 8 shards and the check pass. 212 mutants: 138 caught, 24 missed, 0 timed out, 50 unviable. SC-002: no test container start failure in any log; each shard ends with count `0`. SC-004: 27 mutants in `dto.rs`, `static_files.rs`, `sweeper.rs` caught, 0 missed, 0 timed out (the Verus-proved functions of `static_files.rs` are skipped, R16). The 24 missed mutants are in other files (`rate_limit.rs`, `telemetry.rs`, `extract.rs`, `system.rs`, `server.rs`, `routes/mod.rs`, `problem.rs`, `config.rs`, `repository/src/lib.rs`): outside 004, a follow-up. Same commit: CI run 47949096349 passes every gate.
- [X] T039 Q4 (SC-003): `for i in $(seq 20); do cargo nextest run -p repository || break; done`: 20 of 20 pass.
  Result (2026-12-07, with T043): 20 of 20 pass; count `0` after each.
- [X] T040 Q5 (SC-005): run Q5: old and new harness back to back; reported test time grows by at most 10%; outside time grows by at most 0.5 s per test process that starts a container.
  Result (2026-12-07, load < 2.0, old 67e807d and new 12d34bb back to back, round 0 dropped, rounds 1 and 2): against the old wall-time limit (API 30.5 s, repository 46.0 s) the repository failed (47.5, 49.1 s); owner decision: SC-005 measures reported and outside time (option 1). API reported old 28.0, 28.0 s, new 27.9, 28.9 s (+3.1 % at most); outside old 0.39, 0.39 s, new 2.01, 1.91 s (+1.62 s at most, limit 7 × 0.5 = 3.5 s). Repository reported old 41.6, 44.1 s, new 44.4, 46.0 s (+6.9 % at most, incl. the new `sweeper_schedule` binary, 2.0 s); outside old 0.38, 0.31 s, new 3.07, 3.10 s (+2.78 s at most, limit 9 × 0.5 = 4.5 s). Pass.
- [X] T041 Q6 (SC-006): run `just lint`, `just test`, `just test-repo`, `just tlc`. `just tlc` reports 220,718 distinct states for `TestContainerCleanup`, and `_G1`, `_G2`, `_G3`, `_R3` each report their expected violation. `git diff main -- 'crates/*/src'` shows only the `sweeper::run` signature, its caller, and `crates/testkit/src` additions.
  Result (2026-12-07, 12d34bb + SC-005 docs): `just lint` pass (one commitlint warning on an older commit); `just test` pass (domain mutation score 100 %, 57 caught); `just tlc` pass (`TestContainerCleanup` 220,718 distinct states; `_G1`, `_G2`, `_G3`, `_R3` each report their expected violation); `git diff main` of crate sources: only `sweeper.rs`, its caller `server.rs`, and `testkit/src`. `just test-repo` FAIL: `us1_05_next_run_removes_killed_runs_containers` failed 4 of 37 runs. Cause (diagnostic, reverted): the next run's removal got `409: removal of container … is already in progress` (another test's cleanup removed the same container at the same time), counted it as an engine failure, and warned; the assertion ran while the removal was still in progress. Owner decision: fix (T044). After T044: the testkit container tests 40 of 40 runs pass, no cleanup warning, count `0`; `just test-repo` pass (51 passed, 0 failed); `just lint` pass.
- [X] T042 Check that every `Failing output:` line (T011, T012, T022, T028, T030, T031, T034, T035, T043, T044) and the `Time:` line of T016 are filled and that every row of the traceability tables in [data-model.md](data-model.md#traceability) names an existing test.
  Result (2026-12-07): all 10 `Failing output:` lines and the T016 `Time:` line are filled; every test the traceability tables name exists (CP-1 to CP-4 in `cp_1_to_cp_4_hold_on_random_interleavings`). Added the rows for the T043 and T044 tests; the `us3_04` fault line now reads `sweeper.rs:64`.

---

## Dependencies & Execution Order

- Phase 1 → Phase 2 → US1. US2 and US3 depend on Phase 1 only for build, but share the justfile and harness files with US1: start them after US1 (T020) to avoid conflicts in `crates/repository/tests/common/mod.rs`.
- US2 and US3 are independent of each other, except that both edit `crates/repository` (no common file: US2 `tests/common/mod.rs`, `tests/concurrency.rs`; US3 `src/sweeper.rs`, `tests/sweeper_schedule.rs`).
- Inside US1: T006 → T007 → T008; T009 and T010 parallel to them; T011 after all; T012 (R5 proof) before T013–T015; T017 and T018 after T015.
- Polish after all stories.

## Parallel Opportunities

- T002 beside T001's build check.
- US1: T009 and T010 beside T006–T008; T017 and T018.
- US3: T025 and T026; T027 and T029 (different crates and files); the api half (T027–T030) beside the repository half (T031–T035; T031 and T032 before T033).

## Implementation Strategy

- **MVP**: Phases 1–3 (T001–T020). It ends the container pile-up, which blocks any mutation gate.
- **Then**: US2 (T021–T024), then US3 (T025–T035), then Polish (T036–T042).
- **Gate for T012**: if the `atexit` proof fails, stop; the plan's R5 changes.
