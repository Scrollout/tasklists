# Data Model: Rust Test Hardening

**Feature**: `004-rust-test-hardening` | **Date**: 2026-12-07 | **Plan**: [plan.md](plan.md)

No database or API data changes. The entities below are test-harness state (US1), as modeled in
`formal/TestContainerCleanup.tla`.

## Entities

### Owner (one per test process)

| Field | Type | Rule |
|-------|------|------|
| `token` | UUID v4 string | Fresh per lock-file attempt; names the lock file and labels containers (R3) |
| `lock_file` | open file, `flock(LOCK_EX)` held | Kept open until the process exits; the in-progress mark (FR-004) |
| `recorded` | list of `RecordedContainer` | Appended before each creation (R4) |
| `in_flight` | count, guarded by a mutex and condition variable | Creations sent to the engine, not yet returned (FR-002) |
| `closing` | bool | Set on Ctrl-C or SIGTERM; then no new creation starts (FR-002) |

Created lazily by the first container request of the process. A process that needs no
container creates no owner.

### Lock file

| Field | Rule |
|-------|------|
| Path | `<lock dir>/<token>.lock`; lock dir `$XDG_RUNTIME_DIR/tasklists-test-locks`, else `/tmp/tasklists-test-locks-<uid>` |
| Alive | The file exists and `flock(LOCK_EX \| LOCK_NB)` by another open fails |
| Ended | The file is missing, or a cleanup can lock it; the cleanup then deletes it |

### Test container (`RecordedContainer`)

| Field | Rule |
|-------|------|
| `name` | `tasklists-test-<token>-<n>`, chosen and recorded before creation (R4) |
| `id` | Engine ID, recorded when creation returns; absent if creation failed |
| Labels | `tasklists.test=<api\|repository>` (existing) and `tasklists.test.owner=<token>` |

The FR-005 warning names each container not removed by `id`, else by `name`.

## Owner states

Same states as the model's `phase` and `mark`:

```text
idle ──first container request──▶ running
running: mark none → file → locked → ok   (CheckFile: file gone → none, new token)
running ──all tests done (exit handler)──▶ cleaning
running ──Ctrl-C / SIGTERM──▶ draining ──in_flight = 0──▶ cleaning
cleaning ──own + ended owners removed, warning printed──▶ done (lock file deleted, process exits)
any of running, draining, cleaning ──SIGKILL──▶ killed (kernel drops the lock)
```

Rules:
- A container request waits for mark `ok` (Clar. G1).
- A cleanup lists containers labeled `tasklists.test`. It keeps its own and those whose owner's
  lock file is ended, then deletes ended lock files (FR-003, FR-004).
- If the listing fails, the cleanup removes its recorded containers (Clar. G3).

## Traceability

### Model properties → FR → Rust property test (Principle V)

Property tests in `crates/testkit/tests/containers_properties.rs` run random interleavings of
several owners: start, create, interrupt, kill, cleanup, engine failure. They use the fake
engine, a temporary lock directory, and a fixed seed.

| ID | Model property | FR | Asserts |
|----|----------------|----|---------|
| CP-1 | `NeverRemoveInProgress` | FR-004 | No cleanup removes a container whose owner still holds its lock |
| CP-2 | `OwnContainersGone` | FR-001, FR-002, FR-005 | After an owner's cleanup, only containers whose removal the engine failed remain, and the warning names exactly those |
| CP-3 | `NextRunRemovesKilled` | FR-003 | A cleanup with a working listing removes every listed container of a killed owner, unless the engine failed it |
| CP-4 | `LeftoverRemoved` | FR-003, FR-005 | After more later cleanups than engine failures, no leftover remains |

### Scenarios, edge cases, FRs → tests

| Source | Test | Where |
|--------|------|-------|
| US1.1, US1.2, FR-001 | `us1_01_passing_run_leaves_no_container` | testkit `tests/containers.rs` (child process) |
| US1.3, FR-001, FR-005 (exit code) | `us1_03_failing_run_leaves_no_container_and_keeps_exit_code` | same |
| US1.4, FR-002 | `us1_04_interrupt_during_creation_removes_all` | same |
| US1.5, FR-003 | `us1_05_next_run_removes_killed_runs_containers` | same |
| US1.6, FR-004 | `us1_06_other_runs_containers_keep_running` | same |
| Edge "test starts its own database" | `edge_isolated_database_removed` | same (child starts an isolated container) |
| Edge "engine unreachable", FR-005 | `edge_engine_failure_warns_with_recorded_ids` | testkit unit test (fake engine) |
| FR-005 (exit code unchanged on engine failure) | `edge_engine_failure_keeps_exit_code_and_warns` | testkit `tests/containers.rs` (child process, failing fake engine) |
| Edge "host port in use at container start" (research R12) | `edge_host_port_in_use_starts_on_a_later_attempt`, `edge_host_port_in_use_stops_after_start_attempts`, `edge_other_start_errors_are_not_retried` | testkit `src/containers/start.rs` (unit tests) |
| FR-003, FR-005: two cleanups remove one container at once (research R13) | `edge_two_removals_of_one_container_both_succeed` | testkit `tests/containers.rs` |
| FR-006 | SC-001 runs without the justfile; justfile has no `tasklists.test` removal | quickstart Q1 |
| US2.1, FR-007 | `concurrency::concurrent_adds_from_an_empty_list_stop_at_the_limit` | repository (existing test; its name predates scenario naming and is kept) |
| US2.2, FR-007 | `us2_02_shared_pool_waits_test_db_wait` | repository `tests/concurrency.rs` |
| US3.1, FR-008 | `us3_01_created_at_is_the_injected_instant` | api `tests/lists_http.rs` |
| US3.2, FR-009 | `us3_02_a_255_byte_file_name_is_served` | api `tests/static_files.rs` |
| Edge "255 bytes counts percent-encoded characters as decoded bytes" | `us3_02_a_255_byte_file_name_is_served` (percent-encoded request) | api `tests/static_files.rs` |
| US3.3, FR-010 | `us3_03_each_interval_sweeps_expired_keys` | repository `tests/sweeper_schedule.rs` |
| US3.4, FR-011 | `us3_04_a_hung_sweep_fails_by_its_bound` | same |
| FR-012 | Failing output against each fault recorded in `tasks.md` | implementation |

### Faults for FR-012 (applied by hand once, not kept)

| Test | Fault |
|------|-------|
| `us3_01` | `rfc3339` returns `""`, then `"xyzzy"` (`crates/api/src/dto.rs:90`) |
| `us3_02` | `>` → `>=` at `crates/api/src/static_files.rs:56` |
| `us3_03` | body of `sweeper::run` replaced with `()` |
| `us3_04` | `<` → `>` at `crates/repository/src/sweeper.rs:64` (line 66 before T033) |
