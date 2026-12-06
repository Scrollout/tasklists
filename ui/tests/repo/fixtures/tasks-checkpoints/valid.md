# Tasks: Sample Feature

## Phase 1: Setup (Shared Infrastructure)

- [ ] T001 **Walking skeleton**: send one list title from the form through the API, domain and storage, and show it after reload, with its end-to-end test in `ui/e2e/skeleton.spec.ts`
- [ ] T002 **Tooling parity**: confirm every CI analyzer runs in `just lint`
- [ ] T003 [P] Add the migration folder `crates/repository/migrations/`

---

## Phase 2: Foundational (Blocking Prerequisites)

- [ ] T004 **Security mapping**: map OWASP ASVS 5.0 Level 1 to this feature in `plan.md`
- [ ] T005 Add the `ListTitle` type in `crates/domain/src/list.rs`

**Checkpoint**: Foundation ready

---

## Phase 3: User Story 1 - Create a list (Priority: P1) 🎯 MVP

- [ ] T006 [P] [US1] Write the failing test for `create_list` in `crates/features/tests/create_list.rs`
- [ ] T007 [US1] Implement `create_list` in `crates/features/src/create_list.rs`
- [ ] T008 [US1] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T009 [US1] **Scoped review**: review this story's changes; add one `**Finding**:` task per accepted finding
- [ ] T010 [US1] **Finding**: rename the unclear `do_it` helper in `crates/features/src/create_list.rs`
- [ ] T011 [US1] **Document sync**: make `spec.md` and `data-model.md` describe what US1 built
- [ ] T012 [US1] **Fault tests**: confirm FR-003 (blank title) and FR-004 (storage down) have failing-first tests

**Checkpoint**: User Story 1 works on its own

---

## Phase 4: User Story 2 - Rename a list (Priority: P2)

- [ ] T013 [US2] Implement `rename_list` in `crates/features/src/rename_list.rs`
- [ ] T014 [US2] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T015 [US2] **Scoped review**: review this story's changes; add one `**Finding**:` task per accepted finding
- [ ] T016 [US2] **Document sync**: make `spec.md` and `contracts/openapi.yaml` describe what US2 built
- [ ] T017 [US2] **Fault tests**: confirm FR-007 (stale rename) has a failing-first test

**Checkpoint**: User Stories 1 and 2 work on their own

---

## Phase 5: Polish & Cross-Cutting Concerns

- [ ] T018 [P] Update `README.md`
- [ ] T019 **Late-task count**: count the tasks added after T017, grouped by cause

---

## Phase 6: Convergence

- [ ] T020 Fix the flaky timeout found by CI in `ui/e2e/skeleton.spec.ts`
