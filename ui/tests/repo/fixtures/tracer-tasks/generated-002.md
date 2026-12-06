---

description: "Task list for feature 002: Proved Domain Rules"
---

# Tasks: Proved Domain Rules

**Input**: Design documents from `/specs/002-proved-domain/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/just-verify.md, contracts/trusted-list.md, quickstart.md

**Tests**: Requested. Constitution Principle III (test-first) applies; each statement of a proved rule is written first and fails against a stub body (Principle XI). Repository-level checks are Vitest tests in `ui/tests/repo/`, named after spec scenarios.

**Organization**: Tasks are grouped by user story. The P1 story runs end to end from its first slice; later work grows by scenario, not by layer.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1 to US4)
- Rule IDs PR-n and entry IDs TL-n: [data-model.md](data-model.md)

## Path Conventions

- **Existing workspace**: `crates/{domain,features,repository,api,verus-trusted}/`, `ui/`, `scripts/`, `proofs/`, `.github/`
- Proof annotations live in `crates/domain` next to the code they prove; planted bugs in `proofs/planted/`

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Pins, the repository-check runner, and the optional `verus` feature

- [ ] T001 Add the pins `verus_version`, `verus_zip_sha256`, `verus_rust_toolchain`, `verus_target_dir` and the `repo-checks` recipe (wired into `lint`) in justfile
- [ ] T002 [P] Add ui/vitest.repo.config.ts (node environment, `tests/repo/**`) and exclude `tests/repo/**` in ui/vitest.config.ts
- [ ] T003 [P] Add member `verus-trusted` and `check-cfg` for `verus_only` in Cargo.toml; add optional `vstd`, `verus-trusted` and feature `verus` in crates/domain/Cargo.toml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Only what the first slice needs: install the proof tool and run an empty proof check

- [ ] T004 [P] Write the failing tests `us1_10_download_failure_fails_the_proof_tool_install` and `us1_10_checksum_mismatch_fails_the_proof_tool_install` in ui/tests/repo/verus-tools.test.ts
- [ ] T005 Implement scripts/verus-tools.sh (pinned download, SHA-256 check on every run, `rustup --profile minimal`; reads `VERUS_URL`, `VERUS_CACHE_DIR`) and the `verus-tools` recipe in justfile
- [ ] T006 [P] Create crates/verus-trusted (assumed std facts, TL-8; `forbid(unsafe_code)`) with Cargo.toml and src/lib.rs
- [ ] T007 [P] Create crates/domain/src/verus_specs.rs (`cfg(verus_only)`: `SPEC_MAX_TASKS`, `SPEC_MAX_VERSION`, opaque type specs) and the `cfg(verus_only)` imports in crates/domain/src/lib.rs
- [ ] T008 Add the `verify-proofs` recipe (`cargo verus focus -F verus -p domain`, `--cap-lints=warn`, `verus_target_dir`) in justfile

**Checkpoint**: `just verify-proofs` runs green with zero rules

---

## Phase 3: User Story 1 - A stale status change is proved to be rejected (Priority: P1) 🎯 MVP

**Goal**: The proved `Task::change_status` is the decision every real status change uses; a proof or a planted-bug check fails when the rule breaks

**Independent Test**: Proof check passes on the unchanged code; a planted stale-change bug fails it and names 001 FR-018; the 001 end-to-end stale-change test still shows the current status and the notice

### Slice: a stale status change is decided by the proved rule and shows the notice (US1 #3, #4, #6)

- [ ] T009 [US1] Write the failing proof statement PR-1 (`ensures` clauses ending in `// FR-xxx` comments) on `Task::change_status` against a stub body in crates/domain/src/task.rs
- [ ] T010 [US1] Write the failing proof statement PR-2 on `Version::next` in crates/domain/src/task.rs
- [ ] T011 [P] [US1] Write the failing query-plan test for `lock_task_for_status.sql` in crates/repository/tests/query_plans.rs
- [ ] T012 [US1] Implement `Version::next` and `Task::change_status` so PR-1 and PR-2 verify in crates/domain/src/task.rs (depends on T009, T010)
- [ ] T013 [P] [US1] Add crates/repository/queries/lock_task_for_status.sql (`SELECT ... FOR UPDATE`), rewrite crates/repository/queries/update_task_status.sql without the version predicate, regenerate `.sqlx/`
- [ ] T014 [US1] Change the status path to lock, `Task::change_status`, write, and return `Stale(task as read)` on `Err` in crates/repository/src/pg_task_list_repository.rs (depends on T012, T013)
- [ ] T015 [US1] **End to end**: run `us2_04_second_concurrent_change_is_rejected_with_notice` in ui/e2e/us2.spec.ts and `status_cas.rs` (`just test-repo`) on the composed system; both pass unchanged

### Increment: planted bugs are rejected on every run; version rules and the maximum version (US1 #2, #5, #7)

- [ ] T016 [P] [US1] Write the failing tests `us1_07_*` (accepted bug, patch that does not apply, rejected bug, error in one function, colored output) in ui/tests/repo/planted-runner.test.ts
- [ ] T017 [P] [US1] Write the failing proof statement PR-3 on `Version::new` and implement it in crates/domain/src/task.rs
- [ ] T018 [US1] Implement scripts/check-planted-bugs.sh (`PLANTED_DIR`, `PROOF_CMD`, `VERUS_CMD`, grouped runs in temporary worktrees) and the `verify-planted` and `verify` recipes in justfile (depends on T016)
- [ ] T019 [P] [US1] Add the planted bugs us1_02-change-status-accepts-stale, us1_04-change-status-skips-version, us1_05-change-status-ignores-max, us1_05-version-next-max-inclusive in proofs/planted/*.patch
- [ ] T020 [US1] **End to end**: run `just verify` and ui/e2e/us2.spec.ts; every proof verifies, every planted bug is rejected, the stale-change scenario passes

### Increment: gate 10 in CI behind the path filter (US1 #1, #8)

- [ ] T021 [P] [US1] Add `picomatch` 2.3.1 and `@types/picomatch` to devDependencies in ui/package.json and ui/package-lock.json
- [ ] T022 [US1] Write the failing tests `us1_01_ci_runs_the_same_just_verify_command` and `us1_08_*` in ui/tests/repo/ci-paths.test.ts
- [ ] T023 [US1] Implement scripts/ci-decide.sh (moved from the `Decide` step) and the `proofs` filter in .github/ci-paths.yml
- [ ] T024 [US1] Add job `verify` (gate 10, caches, 15 minute timeout) and add it to `ci-ok` needs in .github/workflows/ci.yml
- [ ] T025 [US1] **End to end**: run `just repo-checks` and `just lint`; `us1_01` and `us1_08_*` pass

### Increment: shipped build has no proof code (US1 #9)

- [ ] T026 [P] [US1] Write the failing test `us1_09_shipped_build_has_no_proof_code` in ui/tests/repo/shipped-build.test.ts
- [ ] T027 [US1] Add the rule "no crate depends on `verus-trusted` or `vstd` except optionally `domain`" in scripts/check-layers.sh
- [ ] T028 [US1] **End to end**: run `just lint` and `just image-check`; `us1_09` and `us1_10_*` pass and the image is unchanged

**Checkpoint**: User Story 1 works end to end

---

## Phase 4: User Story 2 - Version, position, and task-limit rules are proved (Priority: P2)

**Goal**: PR-4 to PR-8 are proved and each rule rejects a planted bug

**Independent Test**: `just verify` passes; each planted bug of this story fails the proof check

### Increment: next position and the 100-task limit (US2 #1, #2, #3, #4)

- [ ] T029 [P] [US2] Write the failing proof statement PR-4 on `Position::new` in crates/domain/src/task.rs
- [ ] T030 [P] [US2] Write the failing proof statements PR-5, PR-6, PR-7 on `TaskList::can_add`, `next_position`, `add_task` in crates/domain/src/task_list.rs
- [ ] T031 [P] [US2] Implement `Position::new` so PR-4 verifies in crates/domain/src/task.rs (depends on T029)
- [ ] T032 [P] [US2] Implement PR-5, PR-6, PR-7 in crates/domain/src/task_list.rs (depends on T030)
- [ ] T033 [P] [US2] Add the planted bugs us2_01-position-new-accepts-zero, us2_01-next-position-skips-position, us2_02-can-add-admits-101st, us2_02-add-task-appends-when-full, us2_03-version-next-off-by-two, us2_04-version-new-accepts-zero in proofs/planted/*.patch
- [ ] T034 [US2] **End to end**: run `just verify` and `us1_21_list_is_full_at_the_limit` in ui/e2e/us1.spec.ts; every proof verifies, every planted bug is rejected, a full list answers 409

### Increment: stored lists with more than 100 tasks or a gap are rejected (US2 #5)

- [ ] T035 [US2] Write the failing proof statement PR-8 on `TaskList::restore` in crates/domain/src/task_list.rs
- [ ] T036 [US2] Implement `TaskList::restore` so PR-8 verifies in crates/domain/src/task_list.rs
- [ ] T037 [P] [US2] Add the planted bugs us2_05-restore-accepts-101 and us2_05-restore-accepts-gap in proofs/planted/*.patch
- [ ] T038 [US2] **End to end**: run `just verify`, `restore_rejects_more_tasks_than_the_limit` and `restore_rejects_positions_that_are_not_one_to_n` (`just test`), and `just test-repo`; all pass

**Checkpoint**: User Stories 1 AND 2 work independently

---

## Phase 5: User Story 3 - What is not proved is listed with its tests (Priority: P3)

**Goal**: One trusted list names every unproved part of 001 FR-010, FR-018, FR-023 with its covering test

**Independent Test**: Every entry names an existing test; every named test passes in its gate

### Increment: trusted list and its check (US3 #1, #2, #3)

- [ ] T039 [US3] Write the failing tests `us3_01_each_entry_states_assumption_reason_and_tests`, `us3_02_every_named_test_exists`, `us3_03_every_rule_part_is_proved_or_listed` in ui/tests/repo/trusted-list.test.ts
- [ ] T040 [US3] Write proofs/trusted-list.md: entries TL-1 to TL-13 and the completeness table for 001 FR-010, FR-018, FR-023 (format: contracts/trusted-list.md)
- [ ] T041 [US3] **End to end**: run `just repo-checks`, then each named test in its gate (`just test`, `just test-repo`, `just e2e`); all pass

**Checkpoint**: User Stories 1 to 3 work independently

---

## Phase 6: User Story 4 - The model check runs only when the model changes (Priority: P4)

**Goal**: Gate 4 (TLC) runs on pull requests only when `formal/`, CI configuration, or the justfile changes; pushes to main run every gate

**Independent Test**: A code-only change skips gate 4; a model change runs it

### Increment: `formal` path filter (US4 #1, #2, #3)

- [ ] T042 [US4] Write the failing tests `us4_01_*` to `us4_04_*` in ui/tests/repo/ci-paths.test.ts
- [ ] T043 [US4] Add the `formal` filter in .github/ci-paths.yml and its output in scripts/ci-decide.sh
- [ ] T044 [US4] Change the `tlc` job condition to `changes.outputs.formal == 'true'` and add the test `us4_05_*` in .github/workflows/ci.yml and ui/tests/repo/workflow-invariants.test.ts
- [ ] T045 [US4] **End to end**: run `just repo-checks`; `us4_01` to `us4_05` pass and `us1_08_*` still pass

**Checkpoint**: All user stories work independently

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, budgets, and the full CI run

- [ ] T046 [P] Add gate 10, the Verus rows, and the upgrade note to AGENTS.md
- [ ] T047 [P] Check the scenario map in specs/002-proved-domain/quickstart.md against the tests of T009 to T045
- [ ] T048 Time a warm `just verify` against SC-005 (2 minutes) and record it in specs/002-proved-domain/research.md R6
- [ ] T049 Run `just lint`, `just test`, `just test-repo`, `just build`, `just e2e`, `just perf` (p95 ≤ 25 ms with the extra lock read)
- [ ] T050 Run the quickstart.md validation and open the pull request to confirm gates 4 and 10 follow the path filter
- [ ] T051 Remove the trial worktree `.claude/worktrees/agent-a4664bf95b616a1dc`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none
- **Foundational (Phase 2)**: needs Setup; holds only what the first slice needs
- **User Stories (Phase 3+)**: need Phase 2; each increment adds only what its scenarios need
- **Polish (Phase 7)**: needs all desired stories

### User Story Dependencies

- **US1 (P1)**: after Phase 2
- **US2 (P2)**: after Phase 2; uses the `verify-planted` runner of US1 (T018)
- **US3 (P3)**: after US1 and US2 (its entries name their tests and proofs)
- **US4 (P4)**: after T023 (`scripts/ci-decide.sh`, `ci-paths.test.ts`)

### Within Each Story

- Failing tests and statements first, then code per layer, then the **End to end** task
- Statements before bodies; SQL and repository before the end-to-end run

### Parallel Opportunities

- T002, T003; T004, T006, T007
- T011 with T009 and T010; T013 with T012
- T029 with T030; T031 with T032
- US4 can run beside US2 after T023

---

## Parallel Example: User Story 1 slice

```bash
Task: "Write the failing query-plan test for lock_task_for_status.sql in crates/repository/tests/query_plans.rs"
Task: "Add crates/repository/queries/lock_task_for_status.sql and rewrite update_task_status.sql"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1 and 2
2. The US1 slice (T009 to T015): the first end-to-end run
3. Remaining US1 increments (T016 to T028)
4. **STOP and VALIDATE**: `just verify`, `just lint`, 001 stale-change e2e

### Incremental Delivery

1. Setup + Foundational → empty proof check
2. US1 → proved stale decision, gate 10 (MVP)
3. US2 → remaining rules; US3 → trusted list; US4 → gate 4 filter

---

## Notes

- [P] tasks = different files, no dependencies
- data-model.md defines no constrained entity fields (rules are PR-n, not fields); no `Entity.field` citations apply
- Commit after each task or logical group
