---

description: "Task list for feature 002 implementation"
---

# Tasks: Proved Domain Rules

**Input**: Design documents from `/specs/002-proved-domain/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/just-verify.md, contracts/trusted-list.md, quickstart.md

**Tests**: Requested. Constitution III (Test-First) applies: each Verus statement fails verification before its body is written; repository-level checks are Vitest tests in `ui/tests/repo/` written first and named after spec scenarios. Fault requirements (FR-007, FR-010, FR-014, FR-017, FR-019) have tests that fail without their handling.

**Organization**: Tasks are grouped by user story. Actor in every story: the maintainer.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1 to US4)
- Rule IDs PR-n and entries TL-n are in [data-model.md](data-model.md)
- Local check command: `just lint` (CI gate 1); proof check: `just verify` (gate 10)

## Path Conventions

- Rust workspace: `crates/domain`, `crates/features`, `crates/repository`, `crates/api`, new `crates/verus-trusted`
- Proof assets: `proofs/` (planted bugs, trusted list); scripts: `scripts/`
- Repository checks: `ui/tests/repo/` (Vitest, `just repo-checks`)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Verus tooling and crate wiring; `just verify` runs green with zero rules

- [ ] T001 **Tooling parity**: confirm every analyzer that CI or the SonarQube server runs also runs in `just lint`; add the missing ones to `justfile` before story work starts. Gate 10 (Verus) stays outside `just lint` by design (AGENTS.md Static analyzers table); `scripts/check-planted-bugs.sh` and `scripts/verus-tools.sh` (T006, T016) MUST be covered by `just shellcheck`
- [ ] T002 Add `vitest.repo.config.ts` (node environment, `tests/repo/**`) in `ui/`, exclude `tests/repo/**` in `ui/vitest.config.ts`, add devDependencies `picomatch` 2.3.1 and `@types/picomatch` to `ui/package.json`, add recipe `repo-checks` to `justfile` and call it from `just lint`
- [ ] T003 [P] Write `ui/tests/repo/verus-tools.test.ts` first: `us1_10_download_failure_fails_the_proof_tool_install` and `us1_10_checksum_mismatch_fails_the_proof_tool_install` (offline via `VERUS_URL`, `VERUS_CACHE_DIR`); both MUST fail before T006 (FR-014)
- [ ] T004 Add pins to `justfile`: `verus_version`, `verus_zip_sha256`, `verus_rust_toolchain` (1.100.0), `verus_target_dir` (`target/verus`) (research R7)
- [ ] T005 [P] Create crate `crates/verus-trusted/` (Cargo.toml, src/lib.rs, `unsafe_code = "forbid"`; assumed std facts, TL-8, from the trial worktree) and register it in root `Cargo.toml` with `check-cfg` for `verus_only`
- [ ] T006 Write `scripts/verus-tools.sh` (download once into `.cache/verus/<version>/`, SHA-256 check on every run, `rustup --profile minimal` toolchain; `VERUS_URL`, `VERUS_CACHE_DIR` overrides) and recipe `verus-tools` in `justfile` (depends on T003, T004)
- [ ] T007 Add optional `vstd` (`=0.0.0-2026-11-29-0413`) and `verus-trusted` dependencies and feature `verus` to `crates/domain/Cargo.toml`; add `cfg(verus_only)` imports in `crates/domain/src/lib.rs` (depends on T005)
- [ ] T008 Create `crates/domain/src/verus_specs.rs` (`#[cfg(verus_only)]`): `SPEC_MAX_TASKS = 100` (FR-023) and `SPEC_MAX_VERSION = 2_147_483_647` (001 T157), each with a requirement comment (research R5) (depends on T007)
- [ ] T009 Add recipes `verify-proofs` (`cargo verus focus -F verus -p domain`, `RUSTFLAGS=--cap-lints=warn`, `CARGO_TARGET_DIR` from `verus_target_dir`) and `verify` (`verus-tools`, `verify-proofs`, `verify-planted`) to `justfile`; `just verify-proofs` MUST pass with zero rules (depends on T006, T008)
- [ ] T010 [P] Add rule to `scripts/check-layers.sh`: no crate depends on `verus-trusted` or `vstd` except optionally `domain`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Planted-bug runner, path filter, and gate 10 in CI; blocks every story

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T011 **Security mapping**: map OWASP ASVS 5.0 Level 1 (constitution, Technology Stack & Engineering Standards) to this feature in `specs/002-proved-domain/security-mapping.md`: list each applicable control with the task that covers it (e.g. proof-tool download integrity → T006, T003; no secrets in CI changes → gitleaks in `just lint`; SQL parameterization of the new query → T032), or defer it with a reason and the phase that will cover it. This replaces a generic "Security hardening" task in the final phase
- [ ] T012 [P] Write `ui/tests/repo/planted-runner.test.ts` first: `us1_07_*` (accepted bug names the rule; patch that does not apply names the patch; rejected bug passes; one function's error does not reject the next function's patch; colored output) (FR-017, FR-019)
- [ ] T013 Write `scripts/check-planted-bugs.sh` (temporary `git worktree` under `target/planted/`, group patches by function, one Verus run per group, `PLANTED_DIR`, `PROOF_CMD`, `VERUS_CMD`, `PLANTED_JOBS` overrides) and recipe `verify-planted` in `justfile` (depends on T012)
- [ ] T014 [P] Write `ui/tests/repo/ci-paths.test.ts` first, using `picomatch` as `dorny/paths-filter` does (`{ dot: true }`, every pattern must match): `us1_01_ci_runs_the_same_just_verify_command`, `us1_08_*`, `us4_01_*` to `us4_05_*` (FR-012, FR-015, FR-016, FR-018)
- [ ] T015 Move the `Decide` step of the `changes` job from inline Bash in `.github/workflows/ci.yml` into `scripts/ci-decide.sh` (filter results in, one output per path-filtered gate plus the reason out) (depends on T014)
- [ ] T016 Add filters `proofs` and `formal` to `.github/ci-paths.yml` (`proofs` as one brace pattern: `{crates/**/*.rs,**/Cargo.toml,Cargo.lock,rust-toolchain.toml,proofs/**}`) (depends on T015)
- [ ] T017 Add job `verify` (Gate 10, `needs: changes`, `if` on `changes.outputs.proofs`, cache `.cache/verus`, toolchain, `target/verus`, 15-minute timeout, log to `target/ci/gate-10.log`) and add it to `ci-ok` `needs` in `.github/workflows/ci.yml`; update `ui/tests/repo/workflow-invariants.test.ts` if a project rule needs it (depends on T013, T016)
- [ ] T018 [P] Update `AGENTS.md`: gate 10 row, Verus rows in the analyzer table, upgrade note for `verus_version`, `verus_zip_sha256`, `verus_rust_toolchain`, `vstd`

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - A stale status change is proved to be rejected (Priority: P1) 🎯 MVP

**Goal**: The proved `Task::change_status` is the decision every real status change uses, from click to stored task to notice

**Independent Test**: `just verify` passes on unchanged code; a planted stale-change bug fails it; the 001 stale-change e2e test still shows the current status and the notice

### Tests for User Story 1 ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T019 [US1] **Walking skeleton**: extends the existing 001 path `PUT …/status` → `set_task_status` → `Task::change_status` → locked read and write in PostgreSQL → `412` and notice; end-to-end test `us2_04_second_concurrent_change_is_rejected_with_notice` in `ui/e2e/us2.spec.ts` MUST stay green before and after T028 (FR-006, TL-6)
- [ ] T020 [P] [US1] Write the PR-1 statement (`ensures` of `Task::change_status`, `// FR-001`, `// FR-002`, `// FR-003`) in `crates/domain/src/task.rs` against a stub body; `just verify-proofs` MUST fail (data-model.md PR-1)
- [ ] T021 [P] [US1] Write the PR-2 statement for `Version::next` (`// FR-002`, `// FR-003`) in `crates/domain/src/version.rs`; `just verify-proofs` MUST fail (PR-2)
- [ ] T022 [P] [US1] Write the PR-3 statement for `Version::new` (`// FR-003`) in `crates/domain/src/version.rs`; `just verify-proofs` MUST fail (PR-3)
- [ ] T023 [P] [US1] Add query-plan test for `lock_task_for_status.sql` in `crates/repository/tests/query_plans.rs` (index-backed, constitution VII); MUST fail first
- [ ] T024 [P] [US1] Write `ui/tests/repo/shipped-build.test.ts`: `us1_09_shipped_build_has_no_proof_code` (no `vstd`, no `verus-trusted` in the api build) (FR-011)

### Implementation for User Story 1

- [ ] T025 [US1] Implement `Version::next` and `Version::new` bodies until PR-2 and PR-3 verify, in `crates/domain/src/version.rs` (depends on T021, T022)
- [ ] T026 [US1] Implement `Task::change_status` body until PR-1 verifies, in `crates/domain/src/task.rs` (depends on T020, T025)
- [ ] T027 [P] [US1] Add planted bugs in `proofs/planted/`: `us1_02-change-status-accepts-stale.patch`, `us1_04-change-status-skips-version.patch`, `us1_05-change-status-ignores-max.patch`, `us1_05-version-next-max-inclusive.patch`, `us2_03-version-next-off-by-two.patch`, `us1_02-version-new-accepts-zero.patch` (header names rule ID, function, requirement; FR-008, FR-017); `just verify-planted` MUST reject each
- [ ] T028 [US1] Add `crates/repository/queries/lock_task_for_status.sql` (`SELECT … FOR UPDATE`), rewrite `update_task_status.sql` without the version predicate, and change `crates/repository/src/pg_task_list_repository.rs` to lock, call `Task::change_status`, write, and return `Stale(task as read)` on error; regenerate `.sqlx/` (research R3; depends on T023, T026)
- [ ] T029 [US1] Re-run the inherited tests unchanged: `status_cas.rs` (`us2_04_two_concurrent_changes_from_one_version_store_exactly_one`), `set_task_status.rs`, `status_http.rs`, and `just e2e` (depends on T028)
- [ ] T030 [US1] Verify gate 9 with the extra lock read (`just perf`, p95 ≤ 25 ms) and time a warm `just verify` against SC-005 (depends on T028)
- [ ] T031 [US1] **Local checks**: run `just lint` and `just verify` and fix every finding in this story's changes
- [ ] T032 [US1] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review medium` on the story's diff)
- [ ] T033 [US1] **Decisions recorded**: every behavior decision made while building this story (e.g. the stale path returns the task as read; a same-status change still advances the version) is a requirement in `specs/002-proved-domain/spec.md` or a rule in `specs/002-proved-domain/data-model.md`; leave the rest of document drift to a convergence pass (e.g. `/speckit-converge`) and automated copy checks
- [ ] T034 [US1] **Fault tests**: confirm every fault requirement of this story (FR-003 max version, FR-007 broken proof, FR-014 tool failure, FR-017 accepted planted bug, FR-019 stale patch, conflicting concurrent change) has a test that fails without its handling

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Version, position, and task-limit rules are proved (Priority: P2)

**Goal**: PR-4 to PR-8 proved; limit and position rules reject their planted bugs

**Independent Test**: `just verify` passes; each planted bug of this story fails the proof check

### Tests for User Story 2 ⚠️

- [ ] T035 [P] [US2] Write PR-4 statement for `Position::new` (`// FR-004`) in `crates/domain/src/position.rs`; MUST fail first
- [ ] T036 [P] [US2] Write PR-5 `TaskList::can_add` and PR-6 `TaskList::next_position` statements (`// FR-004`, `// FR-005`) in `crates/domain/src/task_list.rs`; MUST fail first
- [ ] T037 [P] [US2] Write PR-7 `TaskList::add_task` and PR-8 `TaskList::restore` statements (`// FR-004`, `// FR-005`) in `crates/domain/src/task_list.rs`, with opaque type specs in `crates/domain/src/verus_specs.rs` (TL-10, TL-11, TL-12); MUST fail first

### Implementation for User Story 2

- [ ] T038 [US2] Make PR-4 verify in `crates/domain/src/position.rs` (depends on T035)
- [ ] T039 [US2] Make PR-5 and PR-6 verify in `crates/domain/src/task_list.rs` (depends on T036, T038)
- [ ] T040 [US2] Make PR-7 and PR-8 verify in `crates/domain/src/task_list.rs` (depends on T037, T039)
- [ ] T041 [P] [US2] Add planted bugs in `proofs/planted/`: `us2_01-position-new-accepts-zero.patch`, `us2_01-next-position-skips-position.patch`, `us2_02-can-add-admits-101st.patch`, `us2_02-add-task-appends-when-full.patch`, `us2_05-restore-accepts-101.patch`, `us2_05-restore-accepts-gap.patch`
- [ ] T042 [US2] Confirm US2 #5 inherited tests pass: `restore_rejects_more_tasks_than_the_limit`, `restore_rejects_positions_that_are_not_one_to_n` in `crates/domain/tests/value_objects.rs`
- [ ] T043 [US2] **Local checks**: run `just lint` and `just verify` and fix every finding in this story's changes
- [ ] T044 [US2] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review medium` on the story's diff)
- [ ] T045 [US2] **Decisions recorded**: every behavior decision made while building this story (e.g. a new rejection rule, a limit, an error mapping) is a requirement in `specs/002-proved-domain/spec.md` or a rule in `specs/002-proved-domain/data-model.md`; leave the rest of document drift to a convergence pass (e.g. `/speckit-converge`) and automated copy checks
- [ ] T046 [US2] **Fault tests**: confirm every fault requirement of this story (full list at 100 tasks, stored list over 100 or with a gap, version at maximum) has a test that fails without its handling

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - What is not proved is listed with its tests (Priority: P3)

**Goal**: One trusted list names every unproved part of 001 FR-010, FR-018, FR-023 with a covering test

**Independent Test**: `just repo-checks` passes; renaming a named test fails `us3_02_every_named_test_exists`

### Tests for User Story 3 ⚠️

- [ ] T047 [US3] Write `ui/tests/repo/trusted-list.test.ts` first: `us3_01_each_entry_states_assumption_reason_and_tests`, `us3_02_every_named_test_exists`, `us3_03_every_rule_part_is_proved_or_listed` (FR-009, FR-010; contracts/trusted-list.md); MUST fail first

### Implementation for User Story 3

- [ ] T048 [US3] Write `proofs/trusted-list.md` with entries TL-1 to TL-13 and the completeness table for 001 FR-010, FR-018, FR-023 (data-model.md Trusted list; depends on T047)
- [ ] T049 [US3] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T050 [US3] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review medium` on the story's diff)
- [ ] T051 [US3] **Decisions recorded**: every behavior decision made while building this story (e.g. a new rejection rule, a limit, an error mapping) is a requirement in `specs/002-proved-domain/spec.md` or a rule in `specs/002-proved-domain/data-model.md`; leave the rest of document drift to a convergence pass (e.g. `/speckit-converge`) and automated copy checks
- [ ] T052 [US3] **Fault tests**: confirm every fault requirement of this story (FR-010: a named test is missing) has a test that fails without its handling

**Checkpoint**: User Stories 1 to 3 work independently

---

## Phase 6: User Story 4 - The model check runs only when the model changes (Priority: P4)

**Goal**: Gate 4 (TLC) runs on pull requests only when `formal/`, CI configuration, or the justfile change

**Independent Test**: a code-only change skips gate 4; a `formal/` change runs it

### Implementation for User Story 4

- [ ] T053 [US4] Gate the `tlc` job on `changes.outputs.formal` in `.github/workflows/ci.yml`; `scripts/ci-decide.sh` sets `formal` on the `formal` filter, the `ci` filter, or a push to main (FR-015, FR-016; tests `us4_01` to `us4_05` from T014 MUST now pass)
- [ ] T054 [US4] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T055 [US4] **Scoped review**: review this story's changes with a scoped code review (e.g. `/code-review medium` on the story's diff)
- [ ] T056 [US4] **Decisions recorded**: every behavior decision made while building this story (e.g. a new rejection rule, a limit, an error mapping) is a requirement in `specs/002-proved-domain/spec.md` or a rule in `specs/002-proved-domain/data-model.md`; leave the rest of document drift to a convergence pass (e.g. `/speckit-converge`) and automated copy checks
- [ ] T057 [US4] **Fault tests**: confirm every fault requirement of this story (a `formal/` change that skips gate 4) has a test that fails without its handling

**Checkpoint**: All user stories should now be independently functional

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T058 [P] Add scenario-to-check map to `specs/002-proved-domain/quickstart.md` section 9 if drift is found; run `just check-openapi-copies` unchanged
- [ ] T059 Run `specs/002-proved-domain/quickstart.md` validation sections 1 to 9
- [ ] T060 Full CI run on the pull request; record gate 10 timing against SC-005; remove the trial worktree `.claude/worktrees/agent-a4664bf95b616a1dc`
- [ ] T061 Confirm SC-004: 001 acceptance tests and resource budgets unchanged (`just test`, `just e2e`, `just perf`)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies
- **Foundational (Phase 2)**: Depends on Setup; blocks all user stories
- **US1 (P1)** → **US2 (P2)** share `crates/domain`; US2 reuses `Version`/proof setup from US1
- **US3 (P3)** needs the PR and TL IDs from US1 and US2
- **US4 (P4)**: independent after Foundational (reuses T014, T016)
- **Polish**: after all stories

### Within Each User Story

- Statements and tests first, failing; bodies after
- Domain before repository; story-end tasks last

### Parallel Opportunities

- T003, T005, T010; T012, T014, T018; T020 to T024; T027; T035 to T037; T041

---

## Parallel Example: User Story 1

```bash
Task: "Write the PR-1 statement in crates/domain/src/task.rs"
Task: "Write the PR-2 statement in crates/domain/src/version.rs"
Task: "Add query-plan test in crates/repository/tests/query_plans.rs"
Task: "Write ui/tests/repo/shipped-build.test.ts"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1 and Phase 2
2. Phase 3: US1
3. **STOP and VALIDATE**: `just verify`, `just e2e` stale-change test
4. Merge if ready

### Incremental Delivery

1. Setup + Foundational → gate 10 runs green with zero rules
2. US1 → US2 → US3 → US4, each validated independently

---

## Notes

- [P] tasks = different files, no dependencies
- Commit after each task or logical group
