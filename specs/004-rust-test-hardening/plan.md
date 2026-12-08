# Implementation Plan: Rust Test Hardening

**Branch**: `004-rust-test-hardening` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/004-rust-test-hardening/spec.md`

## Summary

Make every Rust test run remove its own database containers, and close the four test gaps
cargo-mutants found on 2026-12-07.

**Container cleanup (US1, P1)**
- One `containers` module in `testkit`, used by the `api` and `repository` harnesses (R6).
- Each test process is the unit of cleanup (R2). It holds a lock file as its in-progress mark
  (R3), labels and names each container before creating it (R4), and cleans up at exit and on
  Ctrl-C or SIGTERM (R5).
- Cleanup removes the process's own containers, then those of owners whose lock is gone.
- The justfile traps go (FR-006).

**Flaky test (US2)**: the shared repository pool waits up to 30 s, after the cause is captured
once (R7).

**Missed faults (US3)**
- `createdAt` is parsed and compared with the injected instant (R11).
- A 255-byte file name is served (R11).
- `sweeper::run` takes its job, so a paused-clock test drives it tick by tick (R8).
- The sweep has a real-time bound of 30 s with a message naming it (R9).

**Formal model**: `formal/TestContainerCleanup.tla` refined to the lock-file mark and trimmed
to interleavings (R10).

## Technical Context

**Language/Version**: Rust 1.100.1 (`rust-toolchain.toml`), edition per workspace

**Primary Dependencies**:
- Existing: testcontainers 0.27.3, testcontainers-modules 0.15.0, tokio 1.54.1, sqlx 0.8.6,
  time 0.3, proptest 1.
- New `testkit` dependencies behind the `containers` feature: `testcontainers` 0.27 and
  `testcontainers-modules` 0.15 (the start wrapper), `bollard` 0.20.2 (already in `Cargo.lock`
  through testcontainers), `signal-hook` 0.3, `libc` 0.2 (already locked; only for `atexit`), `tokio`.
- New dev features: `time` `parsing` in `api`; tokio `test-util` in `repository`.

**Storage**: PostgreSQL 18 (`18-alpine`) test containers; lock files in
`$XDG_RUNTIME_DIR/tasklists-test-locks` (else `/tmp/tasklists-test-locks-<uid>`)

**Testing**: `cargo test` (gate 5), `cargo llvm-cov nextest` (gates 2–3), cargo-mutants with
`--test-tool nextest`; proptest with a fixed seed for the cleanup properties

**Target Platform**: Linux. Rootless Docker locally
(`DOCKER_HOST=unix:///run/user/1000/docker.sock`); GitHub Actions `ubuntu-24.04` in CI

**Project Type**: web service (axum API, Svelte UI). This feature changes Rust test code, the
`testkit` crate, one product function signature (`sweeper::run`, no behavior change), and the
justfile

**Performance Goals**: SC-005: against the old harness, measured back to back: reported test time
grows by at most 10%; time outside the test binaries grows by at most 0.5 s per test process that
starts a container

**Constraints**:
- No sleeps or wall-clock reads in tests (Principle III).
- No new Python.
- No product behavior change (SC-006).
- FR-007 bound: `TEST_DB_WAIT` = 30 s. FR-011 bound: `SWEEP_BOUND` = 30 s (R7, R9).

**Scale/Scope**: two test packages (`api`, `repository`), about 60 test processes per nextest
run, two nextest runs at once under cargo-mutants

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution v3.10.0. Result before research: **pass with one justified deviation**
(Principle I). Result after design: **pass with two justified deviations** (Principles I and V;
see Complexity Tracking).

### Required per-feature confirmations (Development Workflow & Quality Gates)

| Check | Result | Evidence |
|-------|--------|----------|
| P1 is an end-to-end tracer through UI → API → Features → Domain → Repository | Deviation, justified | P1 is test infrastructure; its tracer runs end to end through the test tool chain: harness, Docker, both test packages, `just test` and `just test-repo`. See Complexity Tracking |
| Every FR, edge case, and P1 fault traces to a test | Pass | [data-model.md](data-model.md) maps each FR, scenario, and edge case to a named test or SC check |
| Layer and crate dependencies follow Principle IV | Pass | `testkit` stays a dev-dependency. `domain` and `features` do not enable its `containers` feature |
| TLA+ model in `formal/` updated and named in the plan | Pass | `TestContainerCleanup` changed; see "Formal model change" below |
| Each domain rule is proved (XI), or on the trusted list | Pass | No domain rule changes |
| OpenAPI contract covers every endpoint and error | Pass | No API change |
| Resource budgets unchanged | Pass | No runtime change; test time capped by SC-005 |
| Principle IX for SQL, limits, config, UI text, error IDs | Pass | One cleanup module for both harnesses. Bounds are named constants (`TEST_DB_WAIT`, `SWEEP_BOUND`). Labels in one place |
| Every artifact produced at image build time | Pass | No build change |

### Principles

| Principle | Result | How this plan complies |
|-----------|--------|------------------------|
| I. Tracer-First | Deviation, justified | See the first row above |
| II. Traceable Requirements | Pass | 12 EARS FRs with scenarios. Faults on the P1 path have **If** … **then** FRs: engine failure (FR-005), slow connection (FR-007), hung sweep (FR-011) |
| III. Test-First | Pass | Each US3 test fails against its fault first, recorded in `tasks.md` (FR-012). The cleanup tests fail on today's harness, which leaks. No sleeps: Ctrl-C waits on a condition variable (R5); the sweep test uses paused time (R8). Tests are named after scenarios (`us1_01_…`) |
| III. Repository level | Pass | Sweep tests run against a real PostgreSQL container |
| IV. Layered Architecture | Pass | `sweeper::run` stays in `repository`; `api` wires the job as before |
| V. Formally Verified Domain | Deviation, justified | One model for this domain, trimmed to interleavings. Header table maps spec IDs to operators. Each invariant traces to an FR and to a proptest (CP-1 to CP-4 in data-model.md), in `testkit`, not in the domain or repository; see Complexity Tracking. TLC with 3 processes, deadlock checking on |
| VI. Contract-First API | Pass | No contract change |
| VII. Resource Efficiency | Pass | Fixes the container pile-up (SC-002) |
| VIII. Container-Native | Pass | No runtime change |
| IX. Single Source of Truth | Pass | See the confirmation row above |
| X. Build-Time Compilation | Pass | No change |
| XI. Proved Domain Code | Pass | Not affected |
| Rust standards: `forbid(unsafe_code)` in every crate | Pass | Through the `testkit` exception of constitution v3.10.0: `testkit` uses `deny(unsafe_code)`; one `libc::atexit` wrapper holds `unsafe` (`#[allow(unsafe_code)]`, `// SAFETY:` comment). The lock uses std `File::try_lock`; signals use `kill` through `std::process::Command` |
| Tooling parity | Pass | The same harness cleans up under `cargo test`, nextest, `just`, and CI. `just lint` covers the new code (clippy, cargo-machete, Semgrep) |

### Formal model change (Principle V)

`formal/TestContainerCleanup.tla` (research R10):
- **Changed**: runs are test processes. The in-progress mark is a lock file with create, lock,
  and check steps. A cleanup deletes the lock files it can lock. Recorded names include
  creations in flight.
- **Added**: design constant `VerifyLockFile`, and the must-fail config
  `TestContainerCleanup_R3.cfg`.
- **Removed**:
  - Test result, exit code, end kind, and `WarningNamesLeftovers`.
  - The justfile action, with `TestContainerCleanup_FR006.cfg`.
- **Verified**: `just tlc`: 220,718 distinct states, no error. `_G1`, `_G2`, `_G3`, and `_R3`
  each violate their expected property.

## Project Structure

### Documentation (this feature)

```text
specs/004-rust-test-hardening/
├── plan.md              # This file
├── research.md          # Phase 0: R1–R11
├── data-model.md        # Phase 1: entities, states, traceability
├── quickstart.md        # Phase 1: validation runs
└── tasks.md             # Phase 2 (/speckit-tasks)
```

No `contracts/`: the feature exposes no interface outside the test suite.

### Source Code (repository root)

```text
crates/testkit/
├── Cargo.toml                    # + feature `containers`; [[bin]] container-child (R6)
├── src/lib.rs                    # + `pub mod containers` behind the feature
├── src/containers/
│   ├── mod.rs                    # new: start wrapper, record, in-flight count, exit and signal hooks (R4, R5)
│   ├── mark.rs                   # new: lock-file in-progress mark (R3)
│   ├── engine.rs                 # new: Engine trait, bollard engine, fake engine (R6)
│   └── cleanup.rs                # new: own and ended-owner removal, FR-005 warning
├── src/bin/container-child.rs    # new: child process the US1 tests run and kill
└── tests/
    ├── containers.rs             # new: us1_01–us1_06 against Docker
    └── containers_properties.rs  # new: CP-1–CP-4 (proptest, fake engine)
crates/repository/
├── Cargo.toml                    # dev: testkit `containers`, tokio `test-util`
├── src/sweeper.rs                # run(interval, job) (R8)
└── tests/
    ├── common/mod.rs             # testkit containers; shared pool waits TEST_DB_WAIT (R7)
    ├── concurrency.rs            # us2_01: the existing concurrent-adds test; us2_02 (R7)
    └── sweeper_schedule.rs       # new: us3_03, us3_04 (R8, R9)
crates/api/
├── Cargo.toml                    # dev: testkit `containers`, time `parsing`
├── src/server.rs                 # passes the sweep job to sweeper::run
└── tests/
    ├── common/mod.rs             # testkit containers
    ├── lists_http.rs             # us3_01 (R11)
    └── static_files.rs           # us3_02 (R11)
formal/
├── TestContainerCleanup.tla      # refined and trimmed (R10)
├── TestContainerCleanup*.cfg     # + VerifyLockFile; _R3.cfg new; _FR006.cfg removed
justfile                          # traps :208, :238, :343 removed; test-repo runs testkit tests
```

**Structure Decision**: existing workspace layout. The cleanup code lives in `testkit` (the
crate for shared test support) behind a feature, so `domain` and `features` tests do not build
Docker crates.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| P1 is not a UI → Repository tracer (Principle I) | P1 fixes the test harness; it has no UI, API, or domain path | A product tracer would test no part of this feature |
| Product signature change: `sweeper::run(interval, job)` | US3.3 needs `run` driven under paused time; a real pool fails under paused time (R8, measured) | Testing `run` unchanged: pool timeouts under paused time, or real waiting (Principle III) |
| Property tests CP-1 to CP-4 live in `testkit`, not in the domain or repository (Principle V) | The invariants are about the test-harness cleanup code, which lives in `testkit` (R6); a test must exercise the code that implements the invariant | Placing them in `repository` tests: they would test no repository code and still need `testkit` |
