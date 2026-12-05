---

description: "Task list for feature 002-proved-domain"
---

# Tasks: Proved Domain Rules

**Input**: Design documents from `/specs/002-proved-domain/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Required. Constitution III: for each proved rule, the statement comes first and
MUST fail verification against a stub body before the real body (XI). Each planted bug is a
standing test of its rule. Repository changes run under the existing 001 tests, which stay
green before and after.

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US4)

## Path Conventions

Rust workspace at the repository root (`crates/*`), scripts in `scripts/`, CI in `.github/`,
proof artifacts in `proofs/` ([plan.md](plan.md#source-code-repository-root)). Start each shell
with `export PATH="$HOME/.cargo/bin:$PATH"`. Port from the trial worktree
`.claude/worktrees/agent-a4664bf95b616a1dc` where a task says so; do not copy its literals
(research R5).

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Verus tooling that runs green with zero proved rules

- [ ] T001 Add pins `verus_version` (`0.2026.11.29.f823b28`), `verus_zip_sha256` (compute from the release asset), and `verus_rust_toolchain` (`1.100.0`) and recipe `verus-tools` to `justfile`, following the `tla-tools` pattern: download into `.cache/verus/<version>/`, check the SHA-256, `rustup toolchain install <pin> --profile minimal`; exit non-zero on download failure or hash mismatch per [contracts/just-verify.md](contracts/just-verify.md#recipes) (research R7, FR-014)
- [ ] T002 [P] Port `crates/verus-trusted/` from the trial (its `Cargo.toml` with `[lints] workspace = true`, `src/lib.rs` with the `NonZeroU32::saturating_add` assumption), and add it as a workspace member plus `unexpected_cfgs` `check-cfg = ["cfg(verus_only)"]` in `Cargo.toml` (research R1, R2)
- [ ] T003 [P] Extend `scripts/check-layers.sh`: only `domain` may depend on `vstd` or `verus-trusted`, and only as optional dependencies; run `just shellcheck` (plan: Principle IV)
- [ ] T004 Add optional `vstd` (`=0.0.0-2026-11-29-0413`) and `verus-trusted`, feature `verus`, and `[package.metadata.verus] verify = true` to `crates/domain/Cargo.toml`; add the `cfg(verus_only)` imports to `crates/domain/src/lib.rs`; create `crates/domain/src/verus_specs.rs` (compiled only under `cfg(verus_only)`) with `SPEC_MAX_TASKS = 100` (`// 001 FR-023`) and `SPEC_MAX_VERSION = 2_147_483_647` (`// 001 T157`) (research R1, R5)
- [ ] T005 Add recipe `verify-proofs` to `justfile` (`RUSTFLAGS=--cap-lints=warn`, `CARGO_TARGET_DIR=target/verus`, `cargo verus focus -F verus -p domain`); confirm `just verify-proofs` reports 0 errors with no rules yet, and that `just lint` (incl. `cargo deny check` for the `vstd` licenses) and `just test` pass unchanged (research R2, FR-011)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Planted-bug runner and gate 10 in CI, used by every story

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T006 Write `scripts/check-planted-bugs.sh`: temporary `git worktree` under `target/planted/`, apply each `proofs/planted/*.patch` with `git apply`, run the proof check with the shared `CARGO_TARGET_DIR`, print one line per patch and fail on an accepted or non-applying patch, remove the worktree on exit; add recipes `verify-planted` and `verify` to `justfile`; ShellCheck-clean (research R6; [contracts/just-verify.md](contracts/just-verify.md#output); FR-008, FR-017)
- [ ] T007 Red-check the runner: a throwaway patch that breaks nothing must report `ACCEPTED` and exit non-zero; a patch that does not apply must report `does not apply`; delete both patches afterwards (FR-017)
- [ ] T008 Add filter `proofs` to `.github/ci-paths.yml` (`crates/**/*.rs`, `**/Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `proofs/**`) and output `proofs` to the `changes` job in `.github/workflows/ci.yml` (true on push to main, on the `ci` filter, or on the `proofs` filter) (research R8, FR-012, FR-018)
- [ ] T009 Add job `verify` "Gate 10 · Code proofs and planted bugs (just verify)" to `.github/workflows/ci.yml`: `needs: changes`, runs on `proofs == 'true'`, caches `.cache/verus`, the pinned toolchain, and `target/verus` (key: `Cargo.lock`, Verus pin, Rust pin), timeout 15 minutes, log to `target/ci/gate-10.log`; add `verify` to `ci-ok` `needs` and its skip rule; add the gate to `scripts/ci-summary.sh`; run `just actionlint` and `just zizmor` (research R8, FR-012, FR-014)

**Checkpoint**: `just verify` passes locally with zero rules; gate 10 exists in CI

---

## Phase 3: User Story 1 - A stale status change is proved to be rejected (Priority: P1) 🎯 MVP

**Goal**: The stale-change decision is proved and is the one real status changes use

**Independent Test**: `just verify` passes; the planted stale-change bug is rejected; the 001
stale-change tests (`us2_04_*`, `us2_05_*`, `random_interleavings_never_lose_an_update`) and
the E2E notice test pass ([quickstart.md](quickstart.md) §2, §3, §5)

### Statements first (red) for User Story 1

- [ ] T010 [US1] Write the PR-2 and PR-3 statements ([data-model.md](data-model.md#proved-rules) PR-2 `Version::next`, PR-3 `Version::new`) on `crates/domain/src/task.rs`, using `SPEC_MAX_VERSION`; with stub bodies (`None`, `Err`), confirm `just verify-proofs` fails with "postcondition not satisfied"; record the output in the task notes
- [ ] T011 [US1] Add the opaque type specs `Task` needs (`TaskId`, `ListId`, `Timestamp`, `TaskTitle`, `Position`, `TaskStatus`, `StaleVersion`) to `crates/domain/src/verus_specs.rs` (research R1)
- [ ] T012 [US1] Write the PR-1 statement on `Task::change_status` in `crates/domain/src/task.rs` per [data-model.md](data-model.md#proved-rules) PR-1 (stale → `Err` and unchanged; fresh below max → status set, version + 1, `updated_at = now`, other fields unchanged; at max → `Err` and unchanged), each clause commented with its FR; with a stub body that always returns `Ok(())`, confirm `just verify-proofs` fails

### Implementation (green) for User Story 1

- [ ] T013 [US1] Restore the real bodies of `Version::next`, `Version::new`, and `Task::change_status` in `crates/domain/src/task.rs` (behavior unchanged); `just verify-proofs` reports 0 errors; `just test` passes (FR-001, FR-002, FR-003)
- [ ] T014 [P] [US1] Add planted bugs to `proofs/planted/` per [contracts/just-verify.md](contracts/just-verify.md#planted-bug-files): `change-status-accepts-stale.patch`, `change-status-skips-version.patch`, `change-status-ignores-max.patch`, `version-next-off-by-two.patch`, `version-next-max-inclusive.patch`, `version-new-accepts-zero.patch`; `just verify-planted` rejects all 6 (FR-008)
- [ ] T015 [US1] Before the repository change: run `just test-repo` and `just test` and record that `status_cas.rs`, `us2_04_*`, and `us2_05_*` pass; add a query-plan test for `lock_task_for_status.sql` to `crates/repository/tests/query_plans.rs` and confirm it fails (file missing) (constitution III)
- [ ] T016 [US1] Add `crates/repository/queries/lock_task_for_status.sql` (task row by id and list id, `FOR UPDATE`) and rewrite `crates/repository/queries/update_task_status.sql` without the version predicate; `just lint` passes sqlfluff and squawk (research R3)
- [ ] T017 [US1] Rewrite `set_task_status_tx` in `crates/repository/src/pg_task_list_repository.rs`: idempotency claim → lock and read → `Task::change_status` → `Stale(task as read)` on `StaleVersion`, `NotFound` on no row, else write and complete; remove the old compare-and-set branch; run `just sqlx-prepare` to refresh `.sqlx/` (research R3, FR-006)
- [ ] T018 [US1] Show the real path uses the proved decision: apply `proofs/planted/change-status-accepts-stale.patch` to the working tree, confirm `us2_04_two_concurrent_changes_from_one_version_store_exactly_one` (`just test-repo`) and `us2_04_stale_if_match_is_412_task_changed_with_the_current_task` (`just test`) fail, then `git apply -R` and confirm `git diff -- crates/` shows only T017's change (FR-006)
- [ ] T019 [US1] Run `just test`, `just test-repo`, `just build`, `just contract`, `just e2e`, and `just perf`; all pass, p95 ≤ 25 ms (SC-004; research R3 cost)

**Checkpoint**: US1 done: stale changes are proved to be rejected on the real path

---

## Phase 4: User Story 2 - Version, position, and task-limit rules are proved (Priority: P2)

**Goal**: The position and 100-task rules are proved wherever domain code applies them

**Independent Test**: `just verify` passes; each planted bug of PR-4–PR-8 is rejected
([quickstart.md](quickstart.md) §2)

### Statements first (red) for User Story 2

- [ ] T020 [US2] Port the trial statements for PR-4 `Position::new` (`crates/domain/src/task.rs`) and PR-5 `TaskList::can_add`, PR-6 `TaskList::next_position` (`crates/domain/src/task_list.rs`) per [data-model.md](data-model.md#proved-rules), replacing the literals with `SPEC_MAX_TASKS`; with stub bodies, confirm `just verify-proofs` fails
- [ ] T021 [US2] Write the PR-7 `TaskList::add_task` and PR-8 `TaskList::restore` statements in `crates/domain/src/task_list.rs` per [data-model.md](data-model.md#proved-rules) (needs `vstd` `Vec` specs); with stub bodies, confirm `just verify-proofs` fails

### Implementation (green) for User Story 2

- [ ] T022 [US2] Restore the real bodies in `crates/domain/src/task.rs` and `crates/domain/src/task_list.rs`, keeping behavior; port the trial's `Position::new` `match` rewrite and the move of `TaskList::create` out of the verified `impl` block; `just verify-proofs` reports 0 errors; `just test` passes with coverage and mutation thresholds (FR-004, FR-005)
- [ ] T023 [P] [US2] Add planted bugs to `proofs/planted/`: `position-new-accepts-zero.patch`, `can-add-admits-101st.patch`, `next-position-skips-position.patch`, `add-task-appends-when-full.patch`, `restore-accepts-gap.patch`, `restore-accepts-101.patch`; `just verify-planted` rejects all 12 patches so far (FR-008, SC-002)
- [ ] T024 [US2] Edge-case check: temporarily change `TaskList::MAX_TASKS` to 101 and confirm `just verify-proofs` fails (spec edge case "limit edited in one place"); revert

**Checkpoint**: US2 done: all 8 rules proved, every rule has a planted bug

---

## Phase 5: User Story 3 - What is not proved is listed with its tests (Priority: P3)

**Goal**: One trusted list, checked in gate 1

**Independent Test**: `scripts/check-trusted-list.sh` passes; renaming a named test makes it
fail ([quickstart.md](quickstart.md) §6)

- [ ] T025 [US3] Write `scripts/check-trusted-list.sh` per [contracts/trusted-list.md](contracts/trusted-list.md#check-rules-scriptschecktrusted-listsh) and confirm it fails (exit 1) against a draft `proofs/trusted-list.md` that names one non-existent test; ShellCheck-clean (FR-010)
- [ ] T026 [US3] Write `proofs/trusted-list.md` with entries TL-1–TL-9 from [data-model.md](data-model.md#trusted-list); the script passes (FR-009)
- [ ] T027 [US3] Call `scripts/check-trusted-list.sh` from the `lint` recipe in `justfile`; `just lint` passes (FR-010)
- [ ] T028 [US3] Completeness review: map every part of 001 FR-010, FR-018, FR-023 to a rule PR-1–PR-8 or an entry TL-1–TL-9 and add the map as a short table under the trusted list in `proofs/trusted-list.md` (SC-003)

**Checkpoint**: US3 done

---

## Phase 6: User Story 4 - The model check runs only when the model changes (Priority: P4)

**Goal**: Gate 4 runs on pull requests only when the formal model, CI, or justfile changes

**Independent Test**: CI on a code-only pull request skips gate 4; a model change runs it
([quickstart.md](quickstart.md) §8)

- [ ] T029 [US4] Add filter `formal` (`specs/*/formal/**`) to `.github/ci-paths.yml`, output `formal` from the `changes` job, and run job `tlc` on `formal`, the `ci` filter, or a push to main in `.github/workflows/ci.yml`; keep the `ci-ok` skip rule; update the reason text and `scripts/ci-summary.sh`; run `just actionlint` and `just zizmor` (research R9, FR-015, FR-016)
- [ ] T030 [US4] On the 002 pull request, confirm from the `changes` job output that gate 4 is skipped and gate 10 runs for a Rust-only commit, and both run for a commit touching `.github/`; record the run IDs in the task notes (SC-006)

**Checkpoint**: US4 done

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T031 [P] Update `AGENTS.md`: CI section (gate 10, path filters `proofs` and `formal`), Static analyzers table (Verus row: scope `crates/domain`, config `justfile` pins and `proofs/`), Verus upgrade note (version, SHA-256, Rust toolchain, `vstd` change together; Dependabot does not track them) (research R7)
- [ ] T032 [P] Add `proofs/README.md`: what `planted/` and `trusted-list.md` hold, how to add a rule's planted bug, and how to run `just verify`
- [ ] T033 Run every step of [quickstart.md](quickstart.md) and fix any drift
- [ ] T034 Push the branch, open the 002 pull request, and confirm all gates pass; record gate 10 cold and warm times against SC-005 (2 runs)
- [ ] T035 With the user's OK: remove the trial worktree (`git worktree remove .claude/worktrees/agent-a4664bf95b616a1dc`), delete branch `worktree-agent-a4664bf95b616a1dc`, the local branch `research-formal-methods`, and `~/.local/verus-trial/`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none; T004 after T002; T005 after T001–T004
- **Foundational (Phase 2)**: after Setup; T007 after T006; T009 after T008
- **US1 (Phase 3)**: after Foundational
- **US2 (Phase 4)**: after Foundational; T021 builds on the type specs of T011, so it starts
  after T011
- **US3 (Phase 5)**: after Foundational; its entries name tests that exist since 001, so it
  can run in parallel with US1 and US2; T028 after US1 and US2
- **US4 (Phase 6)**: after Foundational (it edits the same CI files as T008–T009)
- **Polish (Phase 7)**: after the stories it documents; T034 after all stories

### Within Each User Story

- Statement with a stub body (red) before the real body (green)
- Planted bugs after the rule is green
- US1: repository rewrite (T016–T017) only after the safety net is recorded (T015)

### Parallel Opportunities

- T002 and T003 (different files)
- T014 (patches) while T015 runs the safety net
- T023 (patches) while T024 runs
- US3 (T025–T027) alongside US1 or US2
- T031 and T032

---

## Parallel Example: User Story 1

```text
After T013 (rules green):
  T014 [P] [US1] planted bugs in proofs/planted/
  T015       [US1] record the safety net and add the failing query-plan test
```

## Parallel Example: User Story 3 alongside User Story 2

```text
After Phase 2:
  T020–T024 [US2] crates/domain/src/task.rs, task_list.rs, proofs/planted/
  T025–T027 [US3] scripts/check-trusted-list.sh, proofs/trusted-list.md, justfile lint
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1 and Phase 2: `just verify` green with zero rules, gate 10 in CI
2. Phase 3: stale-change rule proved and used by real status changes
3. **Stop and validate**: [quickstart.md](quickstart.md) §2, §3, §5

### Incremental Delivery

1. US1 → the rule gate 7 missed is proved (MVP)
2. US2 → the remaining FR-010 and FR-023 rules
3. US3 → the trusted list in gate 1
4. US4 → TLC only when the model changes
5. Polish → docs, CI timings, cleanup

## Notes

- Commit only when the user runs `/speckit-git-commit`
- No new Python; scripts are Bash and pass ShellCheck
- Run tests only through `just` recipes
- Stop at any checkpoint to validate a story independently
