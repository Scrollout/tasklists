---

description: "Task list for feature 002: Proved Domain Rules"
---

# Tasks: Proved Domain Rules

**Input**: Design documents from `/specs/002-proved-domain/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Requested. Constitution Principle III (Test-First) and plan.md require each proof statement and each repository-level check to be written first and to fail before the real body. Repository checks are Vitest tests in `ui/tests/repo/`, named after spec scenarios.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3, US4)
- Include exact file paths in descriptions
- Rule IDs (PR-n) and trusted-list IDs (TL-n) are defined in `specs/002-proved-domain/data-model.md`; this feature has no schema change, so no `Entity.field` constraint citations apply

## Path Conventions

- **Rust workspace**: `crates/<crate>/src/`, `crates/<crate>/tests/`
- **Proof assets**: `proofs/`, `scripts/`, `justfile`
- **Repository checks**: `ui/tests/repo/` (Vitest, run by `just repo-checks` inside `just lint`)
- **CI**: `.github/workflows/ci.yml`, `.github/ci-paths.yml`

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 **Walking skeleton**: this feature extends an existing path, so name it and keep its end-to-end test green before any other task. Path: status click → `PUT …/status` → `set_task_status` (`crates/features/src/set_task_status.rs`) → `Task::change_status` (`crates/domain/src/task.rs`) → repository (`crates/repository/src/pg_task_list_repository.rs`) → `412` and notice. Test: `us2_04_second_concurrent_change_is_rejected_with_notice` in `ui/e2e/us2.spec.ts`. Run `just build && just e2e`; record the green baseline in this task
- [ ] T002 **Tooling parity**: compare the analyzers CI gates 1–10 and the quality server run (`ci.yml`, `just sonar`) with `just lint` and the pre-commit hook; add each missing one to `justfile` and `lefthook.yml`. Verus runs through its own command `just verify` (gate 10), not `just lint`: confirm that stays stated in `AGENTS.md`
- [ ] T003 Add the `repo-checks` recipe to `justfile` and create `ui/vitest.repo.config.ts` (node environment, `tests/repo/**`); exclude `tests/repo/**` in `ui/vitest.config.ts`; add `picomatch` 2.3.1 and `@types/picomatch` to devDependencies in `ui/package.json`; call `just repo-checks` from `just lint`
- [ ] T004 [P] Add the pins (`verus_version`, `verus_zip_sha256`, `verus_rust_toolchain`, `verus_target_dir`) to `justfile` and the matching `vstd` pin to `crates/domain/Cargo.toml` (research R7)
- [ ] T005 [P] Create the `crates/verus-trusted/` crate (assumed std facts, from the trial worktree), add it as a workspace member and add `check-cfg` for `verus_only` in `Cargo.toml`; keep `forbid(unsafe_code)`
- [ ] T006 [P] Add the rule "no crate depends on `verus-trusted` or `vstd` except optionally `domain`" to `scripts/check-layers.sh`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T007 **Security mapping**: map OWASP ASVS 5.0 Level 1 (constitution, Standards) to this feature in `specs/002-proved-domain/research.md`: list each applicable control with the task that covers it (e.g. integrity of the downloaded proof tool → T010 checksum; no new input surface → none), or defer it with a reason and the phase that will cover it
- [ ] T008 [P] Write `ui/tests/repo/verus-tools.test.ts` first: `us1_10_download_failure_fails_the_proof_tool_install` and `us1_10_checksum_mismatch_fails_the_proof_tool_install` (offline, via `VERUS_URL` and `VERUS_CACHE_DIR`); both fail before T010 (FR-014)
- [ ] T009 [P] Write `ui/tests/repo/planted-runner.test.ts` first: `us1_07_*` (accepted bug, patch that does not apply, rejected bug, one function's error, colored output; via `PLANTED_DIR` and `PROOF_CMD`); fails before T011 (FR-017, FR-019)
- [ ] T010 Create `scripts/verus-tools.sh` (pinned download, SHA-256 check on every run, pinned toolchain via `rustup`, `VERUS_URL` and `VERUS_CACHE_DIR`) and the `verus-tools` recipe in `justfile`; ShellCheck-clean (FR-013, FR-014)
- [ ] T011 Create `scripts/check-planted-bugs.sh` (temporary worktree per patch; prints the `rejected`, `ACCEPTED`, and `does not apply` lines of `contracts/just-verify.md`; `PLANTED_DIR`, `PROOF_CMD`) and the `verify-planted` recipe (FR-008, FR-017, FR-019)
- [ ] T012 Add the optional `vstd`, `verus-trusted`, and `verus` feature to `crates/domain/Cargo.toml`; create `crates/domain/src/verus_specs.rs` (`cfg(verus_only)`: `SPEC_MAX_TASKS = 100`, `SPEC_MAX_VERSION = 2_147_483_647`, type specs; research R5); add the `cfg(verus_only)` imports to `crates/domain/src/lib.rs`
- [ ] T013 Add the `verify-proofs` recipe (`cargo verus focus -F verus -p domain`, `RUSTFLAGS=--cap-lints=warn`, `CARGO_TARGET_DIR` from `verus_target_dir`) and the `verify` recipe (`verus-tools`, `verify-proofs`, `verify-planted`) to `justfile`; the gate runs green with zero rules (FR-013)
- [ ] T014 [P] Write `ui/tests/repo/ci-paths.test.ts` first: `us1_01_ci_runs_the_same_just_verify_command`, `us1_08_*` (docs-only skips gate 10; Rust, `ci`, `justfile`, and a push to main run it; the gate job reads the `proofs` output); fails before T015
- [ ] T015 Create `scripts/ci-decide.sh` (gate decisions moved out of `ci.yml`, prints the reason per gate) and add the `proofs` filter to `.github/ci-paths.yml` (Rust, Cargo manifests and lockfile, `rust-toolchain.toml`, `proofs/**`) (FR-012, FR-018)
- [ ] T016 Add the `verify` job (gate 10) to `.github/workflows/ci.yml`: runs `just verify`, captures `target/ci/gate-10.log`, reads the `proofs` output of the `changes` job, and joins `ci-ok` `needs`; add the filter decision step that calls `scripts/ci-decide.sh`
- [ ] T017 [P] Write `ui/tests/repo/shipped-build.test.ts`: `us1_09_shipped_build_has_no_proof_code` (no `vstd` or `verus-trusted` in the `api` dependency tree) (FR-011)

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - A stale status change is proved to be rejected (Priority: P1) 🎯 MVP

**Goal**: A machine-checked proof that a stale status change never overwrites a newer one, and the real status change uses that proved decision end to end.

**Independent Test**: Run `just verify` on the unchanged code → passes. Apply `proofs/planted/us1_02-change-status-accepts-stale.patch` → the proof check fails and names 001 FR-018. Run the 001 stale-change end-to-end test → the user sees the current status and the notice.

### Tests for User Story 1

> **NOTE: Write these first and ensure they FAIL before implementation**

- [ ] T018 [P] [US1] Add the PR-1 `ensures` statement on `Task::change_status` in `crates/domain/src/task.rs` with a stub body; `just verify-proofs` fails (FR-001, FR-002, FR-003; first line of each clause ends in `// FR-xxx`)
- [ ] T019 [P] [US1] Add a query-plan test for `lock_task_for_status.sql` in `crates/repository/tests/query_plans.rs`; fails before T023

### Implementation for User Story 1

- [ ] T020 [US1] Implement the `Task::change_status` body in `crates/domain/src/task.rs` until PR-1 verifies (depends on T018)
- [ ] T021 [P] [US1] Add and prove PR-2 `Version::next` and PR-3 `Version::new` in `crates/domain/src/task.rs` (FR-002, FR-003)
- [ ] T022 [P] [US1] Create planted bugs `proofs/planted/us1_02-change-status-accepts-stale.patch`, `us1_04-change-status-skips-version.patch`, `us1_05-change-status-ignores-max.patch`, `us1_05-version-next-max-inclusive.patch`, `us2_03-version-next-off-by-two.patch`, and `us1_03-version-new-accepts-zero.patch`, each with the header line of `contracts/just-verify.md` (FR-008)
- [ ] T023 [US1] Create `crates/repository/queries/lock_task_for_status.sql` (`SELECT … FOR UPDATE`), rewrite `crates/repository/queries/update_task_status.sql` without the version predicate, and regenerate `.sqlx/` (FR-006)
- [ ] T024 [US1] Rewrite the status path in `crates/repository/src/pg_task_list_repository.rs`: claim, lock, `Task::change_status`, then write or roll back to `Stale(task as read)`; keep `crates/features/src/set_task_status.rs` free of the decision; existing `crates/repository/tests/status_cas.rs` and the `us2_04`/`us2_05` tests stay green (depends on T020, T023)
- [ ] T025 [US1] **Local checks**: run `just lint` plus `just verify`, `just test`, `just test-repo` and fix every finding in this story's changes
- [ ] T026 [US1] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review low`); add one `**Finding**:` task per accepted finding
- [ ] T027 [US1] **Document sync**: reconcile spec.md, data-model.md, contracts/ and plan.md with what this story built (rule IDs, planted-bug names, decision flow); record each change in this task
- [ ] T028 [US1] **Fault tests**: confirm every fault requirement of this story has a test that fails without its handling: FR-007 (rule breaks → proof fails), FR-014 (tool missing, `us1_10_*`), FR-017 (`us1_07_*`), FR-019 (`us1_07_*`), version at maximum (FR-003, planted `us1_05-*`), stale change (`us2_04_*`)

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Version, position, and task-limit rules are proved (Priority: P2)

**Goal**: Proofs that a new task takes the next position and that a list never holds more than 100 tasks.

**Independent Test**: Run `just verify` → passes. Each planted bug for PR-4 to PR-8 makes the proof check fail and name its requirement.

### Tests for User Story 2

- [ ] T029 [P] [US2] Add the `ensures` statements of PR-4 (`Position::new`, `crates/domain/src/task.rs`) and PR-5 to PR-8 (`TaskList::can_add`, `next_position`, `add_task`, `restore`, `crates/domain/src/task_list.rs`) with stub bodies; `just verify-proofs` fails (FR-004, FR-005)

### Implementation for User Story 2

- [ ] T030 [P] [US2] Prove PR-4 `Position::new` in `crates/domain/src/task.rs` (FR-004)
- [ ] T031 [US2] Prove PR-5 `can_add`, PR-6 `next_position`, PR-7 `add_task`, and PR-8 `restore` in `crates/domain/src/task_list.rs` (FR-004, FR-005)
- [ ] T032 [P] [US2] Create planted bugs in `proofs/planted/`: `us2_01-position-new-accepts-zero.patch`, `us2_01-next-position-skips-position.patch`, `us2_02-can-add-admits-101st.patch`, `us2_02-add-task-appends-when-full.patch`, `us2_05-restore-accepts-101.patch`, `us2_05-restore-accepts-gap.patch` (FR-008)
- [ ] T033 [US2] **Local checks**: run `just lint`, `just verify`, `just test` and fix every finding in this story's changes
- [ ] T034 [US2] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review low`); add one `**Finding**:` task per accepted finding
- [ ] T035 [US2] **Document sync**: reconcile spec.md, data-model.md, contracts/ and plan.md with what this story built; record each change in this task
- [ ] T036 [US2] **Fault tests**: confirm every fault requirement of this story (list full at 100 → `ListFull`; stored list with more than 100 tasks or a position gap → rejected on load) has a test that fails without its handling: `restore_rejects_more_tasks_than_the_limit`, `restore_rejects_positions_that_are_not_one_to_n`, `us1_21_list_is_full_at_the_limit`, and the planted bugs of T032

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - What is not proved is listed with its tests (Priority: P3)

**Goal**: One trusted list names every part of 001 FR-010, FR-018, FR-023 the proofs do not cover, with the covering test.

**Independent Test**: Read `proofs/trusted-list.md`; every named test exists and passes in CI.

### Tests for User Story 3

- [ ] T037 [P] [US3] Write `ui/tests/repo/trusted-list.test.ts` first: `us3_01_each_entry_states_assumption_reason_and_tests`, `us3_02_every_named_test_exists`, `us3_03_every_rule_part_is_proved_or_listed` (contracts/trusted-list.md); fails before T038 (FR-009, FR-010)

### Implementation for User Story 3

- [ ] T038 [US3] Create `proofs/trusted-list.md` with entries TL-1 to TL-13 and the completeness table for 001 FR-010, FR-018, FR-023 (data-model.md, Trusted list) (FR-009)
- [ ] T039 [US3] Add the scenario → check map (quickstart.md section 9) tests: confirm each named test exists under its name, including the inherited `us2_04_*` tests mapped for US1 #3 and #6 in `specs/002-proved-domain/quickstart.md`
- [ ] T040 [US3] **Local checks**: run `just lint` (includes `just repo-checks`) and fix every finding in this story's changes
- [ ] T041 [US3] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review low`); add one `**Finding**:` task per accepted finding
- [ ] T042 [US3] **Document sync**: reconcile spec.md, data-model.md, contracts/ and plan.md with what this story built; record each change in this task
- [ ] T043 [US3] **Fault tests**: confirm every fault requirement of this story (FR-010: a named test missing or failing fails CI) has a test that fails without its handling: rename one named test and see `us3_02_every_named_test_exists` fail with `TL-<n> names missing test <name>`

**Checkpoint**: User Stories 1 to 3 work independently

---

## Phase 6: User Story 4 - The model check runs only when the model changes (Priority: P4)

**Goal**: Gate 4 (TLC) runs on pull requests only when the formal model, CI configuration, or justfile changes; pushes to main run every gate.

**Independent Test**: A code-only change skips gate 4; a change to `formal/` runs it.

### Tests for User Story 4

- [ ] T044 [P] [US4] Extend `ui/tests/repo/ci-paths.test.ts` first: `us4_01_rust_only_change_skips_gate_4_and_runs_gate_10`, `us4_02_formal_model_change_runs_gate_4`, `us4_03_other_spec_text_and_docs_do_not_run_gate_4`, `us4_04_ci_or_justfile_change_and_push_to_main_run_gate_4`, `us4_05_*` (workflow wiring); fails before T045 (FR-015, FR-016)

### Implementation for User Story 4

- [ ] T045 [US4] Add the `formal` filter (`formal/**`) to `.github/ci-paths.yml`, extend `scripts/ci-decide.sh`, and set the gate 4 (`tlc`) condition in `.github/workflows/ci.yml`; update `ci-ok` `needs`
- [ ] T046 [US4] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T047 [US4] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review low`); add one `**Finding**:` task per accepted finding
- [ ] T048 [US4] **Document sync**: reconcile spec.md, data-model.md, contracts/ and plan.md with what this story built; record each change in this task
- [ ] T049 [US4] **Fault tests**: confirm every fault requirement of this story (a skipped gate never fails the required check; a model change never skips gate 4) has a test that fails without its handling: `us4_02_*`, `us4_04_*`, `workflow-invariants.test.ts`

**Checkpoint**: All user stories should now be independently functional

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T050 [P] Update `AGENTS.md`: gate 10, the Verus rows, the upgrade note for `verus_version`, `verus_zip_sha256`, `verus_rust_toolchain`, and `vstd`
- [ ] T051 Run the full CI on the pull request: all ten gates green, gate 9 p95 ≤ 25 ms with the extra lock read (SC-004, SC-005)
- [ ] T052 Run the `quickstart.md` validation, sections 1 to 9
- [ ] T053 Remove the trial worktree
- [ ] T054 **Late-task count**: count the tasks added after the last story checkpoint (e.g. by convergence, review, or CI findings), grouped by cause (analyzer, review, security, document drift, fault decision, infrastructure); record the counts in this task

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - US1 first (MVP); US2 follows the same crates and gate; US3 and US4 are independent of US2
  - Or sequentially in priority order (P1 → P2 → P3 → P4)
- **Polish (Phase 7)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: After Foundational - no dependency on other stories
- **User Story 2 (P2)**: After Foundational - edits `task.rs`; sequence after US1 to avoid file conflicts
- **User Story 3 (P3)**: After Foundational - the list names tests and rules of US1 and US2 (T038 needs the PR IDs from T018 to T031)
- **User Story 4 (P4)**: After Foundational (T015, T016) - independent of US1 to US3

### Within Each User Story

- Tests and proof statements MUST be written and FAIL before implementation
- Statements before bodies; domain before repository
- Core implementation before checkpoint tasks
- Story complete before moving to next priority

### Parallel Opportunities

- Setup: T004, T005, T006
- Foundational: T008, T009, T014, T017 (tests); T010 and T011 touch different files
- US1: T018 and T019; T021 and T022
- US2: T030 and T032 (after T029)
- US3 T037 and US4 T044 can run in parallel with US2 by different team members (T044 and T014 share `ci-paths.test.ts`: sequence them)

---

## Parallel Example: User Story 1

```bash
# Launch the failing checks for User Story 1 together:
Task: "Add the PR-1 ensures statement on Task::change_status in crates/domain/src/task.rs"
Task: "Add a query-plan test for lock_task_for_status.sql in crates/repository/tests/query_plans.rs"

# Then launch independent implementation:
Task: "Add and prove PR-2 Version::next and PR-3 Version::new in crates/domain/src/task.rs"
Task: "Create planted bugs in proofs/planted/"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: `just verify`, planted bug `us1_02`, and `us2_04_*` end to end
5. Merge if ready

### Incremental Delivery

1. Setup + Foundational → gate 10 runs green with zero rules
2. Add US1 → test independently (MVP)
3. Add US2 → test independently
4. Add US3 → test independently
5. Add US4 → test independently
6. Each story adds value without breaking previous stories

### Parallel Team Strategy

1. Team completes Setup + Foundational together
2. Then: Developer A: US1 then US2; Developer B: US3; Developer C: US4

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Verify tests fail before implementing
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
