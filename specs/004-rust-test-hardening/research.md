# Research: Rust Test Hardening

**Feature**: `004-rust-test-hardening` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

Sources checked on 2026-12-07: crate sources at the locked versions under `~/.cargo/registry`
(testcontainers 0.27.3, tokio 1.54.1, sqlx-core 0.8.6, testcontainers-modules 0.15.0), the
Rust Reference and `std::process::exit` docs, Linux man pages flock(2), fcntl(2), unix(7),
atexit(3), the nextest docs (env vars, signal handling, how it works, test groups, slow tests),
the cargo-mutants timeout docs, the moby-ryuk README, the repository code, and local experiments
against `postgres:18-alpine` (tokio paused time with a real sqlx pool). "Unverified" marks a
claim not confirmed from a primary source.

## R1 · Why containers leak

- **Decision**: the cause is the shared container held in a `static` `OnceCell` in both
  harnesses (`crates/api/tests/common/mod.rs:83`, `crates/repository/tests/common/mod.rs:84-85`).
- **Rationale**: testcontainers 0.27.3 removes a container only in `Drop for ContainerAsync`
  (`src/core/containers/async_container.rs:244-290`), and "Static items do not call drop at the
  end of the program" (Rust Reference, static items). nextest "executes each individual test in a
  separate process" (nexte.st, how it works), so each test process starts and leaks one shared
  container: 27 and 31 per run, as measured.
- **Alternatives considered**: none; this is the observed cause.

## R2 · Cleanup unit: the test process

- **Decision**: each test process is the unit of cleanup. "Test run" in the spec (FR-001 to
  FR-005, Key Entities) is implemented per test process: a process removes its own containers at
  exit and, at its end, the containers of processes that died without cleanup.
- **Rationale**: nextest gives a run id (`NEXTEST_RUN_ID`, nexte.st env vars) but no end-of-run
  hook; its setup scripts run before tests and have no teardown (nexte.st setup scripts).
  `cargo test` gives no run id (unverified absence) and runs test binaries one after another.
  A process is the only unit both runners share. It meets the FRs at run level: a run ends when
  its last process ends, so all its containers are gone (FR-001); FR-004 holds more strictly,
  because no live process's containers are touched, including those of the same run.
- **Alternatives considered**: a run-level identity from `NEXTEST_RUN_ID` or a setup script
  (no teardown in nextest, no id in `cargo test`; fails FR-001 and FR-003); a custom test harness
  (`harness = false`) with teardown (rewrites every test binary and still needs R3–R5).

## R3 · In-progress mark: a held file lock

- **Decision**: before its first container, a process creates a lock file named by a fresh
  token in a shared lock directory (`$XDG_RUNTIME_DIR/tasklists-test-locks`, else
  `/tmp/tasklists-test-locks-<uid>`), takes the lock with std `File::try_lock` (`LOCK_EX | LOCK_NB`; a held lock gives `Err(TryLockError::WouldBlock)`), then checks that
  the path still names the inode it locked; if not, it starts again with a new token. It keeps
  the file descriptor open until exit. A cleanup treats an owner as ended if its lock file is
  missing or it can take the lock; it then removes that owner's containers and deletes the file.
- **Rationale**: std `File::lock` and `try_lock` (stable since Rust 1.89.0) "correspond to the `flock` function on Unix with the `LOCK_EX` [and `LOCK_NB`] flags" (std docs); no `libc` call. flock(2): the lock is released when all descriptors of the open file
  description are closed, which the kernel does on any process exit, including SIGKILL. The
  inode check closes the race where a cleanup locks and deletes a new file before its owner
  locks it; the TLA+ model checks this race (R10). The std docs say nothing about `O_CLOEXEC`; whether
  test subprocesses inherit the lock is unverified; a test in T013 decides (if it fails: stop and report).
- **Alternatives considered**: POSIX `fcntl` locks (dropped on any close of the file by the
  process: fcntl(2)); an abstract Unix socket (unix(7); Linux-only, scoped to a network
  namespace, unverified); pid plus `/proc/<pid>/stat` start time (zombies keep a `/proc` entry,
  pid namespaces); Ryuk, the testcontainers reaper (no Rust support in 0.27.3, issue
  testcontainers-rs#577; needs a privileged container with the Docker socket; no rootless
  guidance found; removes containers itself, so it cannot meet FR-002's drain or FR-005's
  warning).

## R4 · Container labels and recorded names

- **Decision**: each container gets the existing package label (`tasklists.test=api` or
  `repository`) and an owner label `tasklists.test.owner=<token>`. The harness chooses each
  container's name (`tasklists-test-<token>-<n>`) and records it before it asks the engine to
  create the container, then records its ID when `create` returns. The FR-005 warning names
  each container by its recorded ID, or by its recorded name if the engine failed before
  returning an ID.
- **Rationale**: a name chosen before creation is recorded even if creation fails after the
  container exists, so the warning can always name it; the Docker Engine API takes "ID or name
  of the container" on its container paths. testcontainers 0.27.3 sets both through
  `ImageExt::with_container_name` and `with_label` (`core/image/image_ext.rs`). The ID is known
  only after `create` returns (`async_runner.rs:372`). The owner label lets a cleanup find a
  dead owner's containers; removing a name the engine does not know counts as removed.
- **Alternatives considered**: recording engine ids after creation (misses a container whose
  creation failed after it existed); label only, no record (a failed listing leaves nothing to
  name, spec Clarification G3).

## R5 · When cleanup runs

- **Decision**:
  - **Normal end, failing or panicking test**: an exit handler registered with `atexit`
    removes the process's recorded containers, then reaps ended owners. It runs the Docker calls
    on a new thread with its own current-thread Tokio runtime.
  - **Ctrl-C and SIGTERM**: a `signal-hook` thread, independent of the test runtime, stops new
    container requests, waits on a condition variable until creations in progress have finished
    (FR-002, no sleeps), runs the same cleanup, then ends the process with the default action
    (`emulate_default_handler`).
  - **SIGKILL**: nothing runs; a later process reaps the containers (FR-003).
  - **Engine failure**: the warning on stderr names each recorded container not removed; test
    results and the exit code are unchanged (FR-005).
- **Rationale**: `std::process::exit` runs no destructors but "execute[s] exit handlers
  registered with atexit", and returning from `main` calls `exit` (std docs); the libtest
  harness ends through one of these, also when tests fail. atexit(3) handlers do not run when a
  signal kills the process, hence the signal thread. nextest gives each test its own process
  group and forwards the signal it received, then kills after a grace period (nexte.st, signal
  handling); a cleanup cut short by that kill leaves its containers to the next process (US1.5).
  testcontainers' own `watchdog` feature is unsuitable: it handles signals only, does not wait
  for creations in progress, and `expect`s each removal, so an engine failure panics
  (`src/watchdog.rs`).
- **Alternatives considered**: the `watchdog` feature (above); justfile traps (FR-006 forbids
  them); `Drop` of a guard in a static (never runs, R1).
- **Unsafe**: the `atexit` registration is the single allowed `unsafe` (constitution v3.10.0): one function in `testkit` with `#[allow(unsafe_code)]` and a `// SAFETY:` comment; `testkit` uses `#![deny(unsafe_code)]`.
- **Risk**: async Docker calls from an `atexit` handler are untested here (unverified). The
  first implementation task proves it under both runners before the rest is built on it.

## R6 · Where the cleanup code lives, and the engine seam

- **Decision**: a `containers` module in `crates/testkit`, behind a `containers` cargo feature,
  used by both harnesses. The engine sits behind a small trait (`list by label`, `remove by
  name`) with a `bollard` implementation and an in-memory fake for unit tests. New
  dependencies of `testkit` (feature-gated): `testcontainers` and `testcontainers-modules` (the
  start wrapper), `bollard` (0.20.2, already locked through testcontainers), `signal-hook`,
  `libc` (only for the `atexit` registration, R5). Property-based tests (`proptest`, fixed seed)
  drive random interleavings of several owners against the fake engine and a temporary lock
  directory and assert the model's properties (Principle V); one test process can play several
  owners, because flock(2) treats each `open` of a file as an independent lock holder.
- **Rationale**: one implementation for two harnesses (Principle IX). The feature keeps Docker
  crates out of the `domain` and `features` test builds, which also use `testkit`. The trait
  lets unit tests drive engine failures (FR-005) without Docker, and lets later
  model-based tests replay model behaviors against a fake engine, the approach that worked in
  MongoDB's test-case generation from a TLA+ spec (Davis et al., arXiv 2006.00915).
- **Alternatives considered**: a new crate (more workspace structure for the same code);
  copying the code into both harnesses (two sources of truth); the `docker` CLI (an extra
  runtime dependency for tests).

## R7 · Repository pool wait under load (FR-007)

- **Decision**: first capture the cause of the 2026-12-07 failure under the same load (the
  error log of `storage_unavailable`, `pg_task_list_repository.rs:30-34`). Then raise the
  shared pool's acquire and statement timeouts to `TEST_DB_WAIT` = 30 s in
  `crates/repository/tests/common/mod.rs` (`shared_db`, line 78). Pools of isolated databases
  keep `ACQUIRE_TIMEOUT` (2 s): the storage-failure tests wait `ACQUIRE_TIMEOUT + MARGIN` for a
  stopped database (`storage_failure.rs:32`), and 30 s there would break SC-005. Product
  defaults stay unchanged. Add a nextest test group only if the captured cause is CPU
  starvation under nextest.
- **Rationale**: sqlx's acquire timeout covers waiting for a free connection and opening one
  (`pool/inner.rs`), and the test serializes 120 adds on one list's row lock with a 32-connection
  pool, so a 2 s bound can expire while containers start. A longer bound keeps the test's
  assertions (exactly 100 created, 20 rejected) and is deterministic. Readiness is already
  waited for (`testcontainers-modules` postgres waits for the ready log line). 30 s is the bound
  FR-007 asks the plan to state.
- **Alternatives considered**: a nextest test group (`max-threads`; nexte.st test groups) as
  the only fix (gate 5 runs `cargo test`, which ignores it); `with_startup_timeout` (helps
  container start, not pool acquire).

## R8 · Sweep schedule under controlled time (FR-010)

- **Decision**: change `sweeper::run` to take the interval and the sweep job:
  `run(interval, job)` keeps today's body (`interval`, `MissedTickBehavior::Delay`, `tick`,
  job). `crates/api/src/server.rs:119` passes a job that calls `sweep_expired` with the same
  arguments as today. The test runs `run` on a paused current-thread runtime with a job that
  runs the real `sweep_expired` through `spawn_blocking` on the shared runtime that owns the
  pool, reports each finished sweep on a channel, and checks the database after each
  `tokio::time::advance(interval)`.
- **Rationale**: `tokio::time::pause` needs a current-thread runtime, and the paused clock
  auto-advances "even while waiting for I/O" (tokio `time/clock.rs`); measured: a real sqlx pool
  on a paused runtime fails with `PoolTimedOut`. `spawn_blocking` inhibits auto-advance
  (`runtime/blocking/schedule.rs`), and measured: sweeps complete at virtual 0 h, 1 h, 2 h, 3 h.
  Taking the job as a parameter makes a `run` with an empty body fail the test (US3.3), which a
  wrapper around an untested inner loop would not. Behavior is unchanged (SC-006); the API
  test at `crates/api/tests/upkeep.rs` already uses this shape for `run_upkeep`.
- **Alternatives considered**: `run` unchanged on a paused runtime (fails: pool timeouts);
  unchanged on a real runtime with a tiny interval (waiting, forbidden by Principle III); a
  channel tick source instead of `interval` (no longer tests the interval or `Delay`).

## R9 · Bound for a sweep that never ends (FR-011)

- **Decision**: wrap the real `sweep_expired` in `tokio::time::timeout(SWEEP_BOUND, …)` on the
  unpaused shared runtime, inside the bridge of R8; on expiry the test panics with
  "idempotency sweep did not finish within 30s". `SWEEP_BOUND` = 30 s.
- **Rationale**: under paused time a test-side timeout would fire at the first idle moment, and
  the hung sweep runs in a blocking thread where auto-advance is off, so the bound must be real
  time. The sweep tests use the shared pool. It waits up to `TEST_DB_WAIT` (30 s, R7) for a
  connection and for a statement. `SWEEP_BOUND` equals that wait. If the database stalls
  longer: the sweep did not finish, and the message is true. Measured (2026-12-07): both
  sweep tests end in about 2 s, container start included. `cargo test`
  has no per-test timeout and nextest's `slow-timeout` kills without naming the sweep (nexte.st
  slow tests); cargo-mutants reports a timeout, not a catch (mutants.rs timeouts).
- **Alternatives considered**: a runner timeout (no message, not under `cargo test`).

## R10 · TLA+ model change (Principle V)

- **Decision**: one model for the test-container cleanup domain (constitution v3.9.0
  Principle V), refined to the plan and trimmed to interleavings:
  - Runs are test processes (R2). The in-progress mark is a lock file: create, lock, check
    (R3); a cleanup deletes the lock files it can lock. Names are recorded before creation (R4).
  - New design constant `VerifyLockFile`; `TestContainerCleanup_R3.cfg` sets it to `FALSE` and
    must violate `NeverRemoveInProgress`.
  - Removed: test result, exit code, end kind, and warning text (`WarningNamesLeftovers`), and
    the justfile action with `TestContainerCleanup_FR006.cfg`. They are no interleavings: unit
    tests cover FR-005's results and warning; SC-001 covers FR-006.
  - Bounds: 3 processes, 1 container each, 2 engine failures (a failed listing and a failed
    removal can meet in one cleanup, FR-005). The edge case "a test that starts its own
    database" needs 2 containers per process; TLC did not finish that in 10 minutes, so a test
    covers it (`edge_isolated_database_removed`) and the model header says so.
  - TLC (2026-12-07): 220,718 distinct states, no error; `_G1`, `_G2`, `_G3`, `_R3`
    each violate their expected property (the `_R3` trace: a cleanup deletes a new lock file
    before its owner locks it, the owner proceeds, a later cleanup removes its container).
- **Rationale**: the plan adds steps the spec-level model treated as one atomic `Announce`; the
  lock-file race of R3 is exactly the interleaving bug model checking finds. MongoDB's
  trace checking failed where the spec was coarser than the code (Davis et al., arXiv
  2006.00915), so each model step matches one code step.
- **Alternatives considered**: a second, detailed model checked as a refinement of the current
  one (more structure than this feature needs).

## R11 · `createdAt` and the 255-byte name (FR-008, FR-009)

- **Decision**: FR-008: parse `createdAt` with `time::OffsetDateTime::parse(…, &Rfc3339)` and
  compare it with the injected clock's instant; add the `parsing` feature to the `time`
  dev-dependency of `api`. FR-009: write a file whose name is exactly 255 bytes into the test's
  static directory and assert it is served with its content (not the SPA fallback).
- **Rationale**: the spec accepts any RFC 3339 rendering of the instant (Clarification); a
  255-byte name is valid on Linux (`NAME_MAX`), and with `>=` at `static_files.rs:56` the file
  is treated as unreadable and the fallback is served instead.
- **Alternatives considered**: comparing the exact string (rejected by the Clarification).

## R12 · Host port in use at container start (rootless Docker)

- **Decision**:
  - If Docker picks the host port and the start fails with "address already in use": start a
    new container.
  - Stop after `START_ATTEMPTS` (3) attempts. Write one stderr line for each retry.
  - Other start errors get one attempt. A port the caller chose gets one attempt.
  - Code: `crates/testkit/src/containers/start.rs`, called by `start_postgres`.
  - Each attempt is a new recorded creation (R4). Cleanup and the model do not change.
- **Evidence**:
  - Phase 6 runs, 2026-12-07, rootless Docker 29.10.1, `rootlesskit --port-driver=builtin`.
  - 4 of the first 11 runs failed at container start:
    `RootlessKit PortManager.AddPort(): listen tcp4 0.0.0.0:<port>: bind: address already in use`.
  - No test assertion failed.
  - Every failing port (34784–35414) is in the host's ephemeral range
    (`ip_local_port_range` 32768–60999). Outgoing connections of the tests use this range too.
  - One report shows the same error under concurrent starts on rootless Docker (ma.ttias.be,
    "Dealing with concurrent bridge-network creates & host-port races in Docker"). It advises
    not to publish host ports. The tests connect from the host, so they need host ports.
- **Not verified**:
  - Which host socket held each port.
  - Whether rootful Docker (CI) shows the same conflict.
- **Supersedes**: the T016 owner note "no retry". That note was made when the failure was rare.
- **Alternatives considered**:
  - A host setting, e.g. a narrower kernel ephemeral range: not in the repo, so CI and other
    machines do not get it.
  - Ports chosen by the harness: the same race (see `free_port`).

## R13 · Two cleanups remove one container at the same time

- **Decision**:
  - If Docker answers a removal with `409` "removal of container … is already in progress":
    wait until that removal ends, then count the container as removed.
  - The wait uses Docker's `removed` wait condition (`POST /containers/{id}/wait`), not polling.
  - A wait longer than `REMOVAL_WAIT` (30 s), or a failed wait, counts as a failed removal:
    cleanup warns (FR-005) and the next test run removes the container.
  - Code: `DockerEngine::remove` in `crates/testkit/src/containers/engine.rs`.
- **Evidence**:
  - T041, 2026-12-07: `us1_05_next_run_removes_killed_runs_containers` failed 4 of 37 runs.
  - A diagnostic (reverted) printed the engine error of the failed removal:
    `Docker responded with status code 409: removal of container <id> is already in progress`.
  - Each test of the `containers` binary starts a child run; each child run's cleanup removes
    the containers of killed runs (FR-004), so two of them can remove one container at once.
  - The engine counted the 409 as a failure and returned before Docker had removed the
    container; the test then listed it (`running: false`).
  - `edge_two_removals_of_one_container_both_succeed` (two threads, one barrier) got the same
    409 in 3 of 3 runs before the change.
  - The `removed` condition: Docker Engine API v1.52, operation `ContainerWait`, query
    parameter `condition`, enum `not-running`, `next-exit`, `removed`; `404` "no such container"
    (<https://docs.docker.com/reference/api/engine/version/v1.52.yaml>).
- **Model**: `formal/TestContainerCleanup.tla` treats a removal as one step, so it does not
  change.
- **Alternatives considered**:
  - Count the 409 as removed at once: the caller then sees the container for a short time
    after the call returns, which is the failure above.
  - Make the test wait: the warning in the next run's output would stay false.

## R14 · Mutation run over api and repository on GitHub CI

- **Decision**:
  - `just mutants-api-repo k/n` runs one shard of the cargo-mutants run (`--shard`, round-robin,
    `--jobs 1`); copies build under `target/mutants-tmp`.
  - `just mutants-api-repo-check n` joins the shards: `scripts/check-mutants-api-repo.sh`
    (tested by `ui/tests/repo/mutants-check.test.ts`).
  - `.github/workflows/mutants.yml` runs 8 shards in parallel, then the check. Trigger: the
    `mutants` label on a pull request, or `workflow_dispatch`. It is not a gate of `ci.yml`.
- **Evidence**:
  - Local T038, 2026-12-07, 15 GB RAM: `--jobs 2` was stopped for low memory after 148 of 234
    mutants (about 40 min); the copies took 13 GB.
  - 234 mutants split as 29–30 per shard, 6–7 of them in the targeted files (`--list`).
  - GitHub-hosted `ubuntu-24.04` in public repositories: 4 CPU, 16 GB RAM, 14 GB SSD; "free and
    unlimited on public repositories"; 6 h per job; 20 concurrent jobs on Free
    (<https://docs.github.com/en/actions/reference/runners/github-hosted-runners>,
    <https://docs.github.com/en/actions/reference/limits>).
  - `pull_request` runs the workflow of the merge commit and has the `labeled` activity type, so
    the label works before the file is on `main`
    (<https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request>).
  - `workflow_dispatch` triggers only if the file is on the default branch (same page,
    `workflow_dispatch`; read from a summary of the page, not verbatim).
- **Not verified**: whether one shard's build fits in the runner's disk; the first run shows it.
- **Alternatives considered**:
  - A job in `ci.yml`: about 3 h of runner time on every pull request.
  - One local run with `--jobs 1`: about 3–4 h with the machine busy.

## R15 · A child process holds a copy of another test's lock file

- **Decision**: `a_child_process_does_not_inherit_the_lock` moves from the `mark` unit tests to
  its own test binary, `crates/testkit/tests/mark_child.rs`. No unit test of the library starts
  a child process.
- **Evidence**:
  - CI run 47930127559, gate 5: `a_held_lock_file_is_alive_and_a_released_one_is_ended` failed
    with "a released lock must count as ended".
  - Local loop of the `mark` unit tests, 2026-12-08: 319 of 2000 runs failed. Without the
    child-process test: 0 of 2000. With one test thread: 0 of 2000. After the move: 0 of 2000,
    and all library tests 0 of 300.
  - Between fork and exec, a child holds a copy of every open file of the parent; `O_CLOEXEC`
    closes them only at exec. An `flock` lock belongs to the open file description and stays
    held until every copy is closed (`flock(2)`).
- **Product effect**: none. A copy can only make a live owner look alive a moment longer
  (FR-004 stays safe); a process that ends closes all its copies.

## R16 · Mutants that hang or allocate without end

- **Decision**:
  - The nextest profile `mutants` (`.config/nextest.toml`): `slow-timeout = { period = "60s",
    terminate-after = 2 }`. `just mutants-api-repo` selects it with `NEXTEST_PROFILE=mutants`.
  - `.cargo/mutants.toml` `exclude_re` skips the six functions of `static_files.rs` that carry a
    Verus spec (`unreadable`, `segment_end`, `contains_zero`, `percent_decode`, `escape_value`,
    `hex_digit`; owner decision 2026-12-08). Gate 10 proves their results, and their loops have a
    `decreases` clause, so a mutant that changes a result or loops forever breaks the proof.
- **Evidence**:
  - Mutants run 47929017645 (8 shards on `57f6827`): `sweeper.rs:64` `<` → `>` timed out after
    `us3_03` and `us3_04` had failed (another sweep test without a bound kept running);
    `static_files.rs:72` `+=` → `*=` (an endless loop in `percent_decode`) timed out.
  - Shard 5 ended with "The hosted runner lost communication with the server … starves it for
    CPU/Memory". Its mutant `static_files.rs:76` `+=` → `*=` loops and pushes bytes without end:
    run locally under a 2 GiB limit, the test binary reached 774 MB RSS in 3 s and aborted with
    "memory allocation of 167772160 bytes failed".
  - nextest: "By default, tests that time out are treated as failures"; profiles by `--profile`
    or `NEXTEST_PROFILE` (<https://nexte.st/docs/features/slow-tests/>,
    <https://nexte.st/docs/configuration/env-vars/>).
  - cargo-mutants kills a test run only at its own timeout, 5 times the baseline
    (<https://mutants.rs/timeouts.html>).
  - Under a 4 GiB limit, the api and repository tests build and pass (140 of 140).
  - A per-process limit was tried first: `ulimit -v` 6 GiB. A cold build passed under it (70 s),
    and `static_files.rs:183` `+=` → `*=` was caught (SIGABRT, "memory allocation of 8589934592
    bytes failed"). With `static_files.rs:187` `+=` → `*=`, nextest ran 8 such tests at once,
    each growing toward the limit, and the 15 GB machine ran out of memory.
- **Alternatives considered**:
  - A total memory limit (cgroup, `systemd-run --user --scope -p MemoryMax=… -p
    OOMPolicy=continue`): works locally (the kernel ends only the largest process); on GitHub
    runners it needs a user systemd manager, not verified.
  - A nextest wrapper script per test binary (`prlimit`): experimental in nextest
    (<https://nexte.st/docs/configuration/wrapper-scripts/>).
  - `--cargo-arg=--profile=mutants` (mutants.rs): `cargo mutants --help` says "Additional args for
    all cargo invocations", so the build would also get `--profile`, where it names a cargo build
    profile.

## R17 · Two sweep tests share one database

- **Decision**: `us3_03` and `us3_04` in `crates/repository/tests/sweeper_schedule.rs` each hold
  one static lock (`ONE_SWEEP_TEST`) for their whole run, so under `cargo test` they never
  sweep at the same time. Under nextest each test is its own process with its own database.
- **Evidence**:
  - CI run 47952993992 on `6f4124c`, gate 5 (`cargo test`): `us3_03` failed with "sweep 0 left
    expired keys", left 5, right 0. The same tests passed 20 of 20 under nextest (T039) and in
    the earlier CI runs.
  - The schedule test's cutoff reaches the bound test's keys (`SCHEDULE_OFFSET`,
    `BOUND_OFFSET`). The batch query deletes the oldest keys first (`ORDER BY created_at
    LIMIT $2`), so it picks the bound test's keys; `sweep_expired` stops when a batch deletes
    fewer rows than the batch size.
  - PostgreSQL 18, two sessions, 2026-12-08: while one session deleted the 5 oldest rows, the
    batch delete (`LIMIT 2`) in the other waited, then deleted 0 rows; all 5 newer rows stayed.
  - 40 local runs of the test binary did not fail before the change; 20 of 20 pass after it.
- **Product effect**: none for 004. Two API instances that sweep at once can end a sweep early;
  the next interval deletes the rest.
- **Alternatives considered**: an isolated database for one test (one more container per run).
