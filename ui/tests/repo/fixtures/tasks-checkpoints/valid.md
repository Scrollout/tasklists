# Tasks: Sample Feature

## Phase 1: Setup (Shared Infrastructure)

- [ ] T001 **Tooling parity**: confirm every CI analyzer runs in `just lint`
- [ ] T002 [P] Add the migration folder `crates/repository/migrations/`

---

## Phase 2: Foundational (Blocking Prerequisites)

- [ ] T003 **Security mapping**: map OWASP ASVS 5.0 Level 1 to this feature in `plan.md`
- [ ] T004 Add the `ListTitle` type in `crates/domain/src/list.rs`

**Checkpoint**: Foundation ready

---

## Phase 3: User Story 1 - Create a list (Priority: P1) 🎯 MVP

- [ ] T005 [US1] **Walking skeleton**: send one list title from the form through the API, domain and storage, and show it after reload, with its end-to-end test in `ui/e2e/skeleton.spec.ts`
- [ ] T006 [P] [US1] Write the failing test for `create_list` in `crates/features/tests/create_list.rs`
- [ ] T007 [US1] Implement `create_list` in `crates/features/src/create_list.rs`
- [ ] T008 [US1] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T009 [US1] **Scoped review**: review this story's changes with a scoped code review
- [ ] T020 [US1] **Finding**: rename the unclear `do_it` helper in `crates/features/src/create_list.rs`
- [ ] T010 [US1] **Decisions recorded**: the blank-title rejection decided in US1 is FR-003 in `spec.md`
- [ ] T011 [US1] **Fault tests**: confirm FR-003 (blank title) and FR-004 (storage down) have failing-first tests

**Checkpoint**: User Story 1 works on its own

---

## Phase 4: User Story 2 - Rename a list (Priority: P2)

- [ ] T012 [US2] Implement `rename_list` in `crates/features/src/rename_list.rs`
- [ ] T013 [US2] **Local checks**: run `just lint` and fix every finding in this story's changes
- [ ] T014 [US2] **Scoped review**: review this story's changes with a scoped code review
- [ ] T015 [US2] **Decisions recorded**: the 409 for a stale rename is FR-007 in `spec.md`
- [ ] T016 [US2] **Fault tests**: confirm FR-007 (stale rename) has a failing-first test

**Checkpoint**: User Stories 1 and 2 work on their own

---

## Phase 5: Polish & Cross-Cutting Concerns

- [ ] T017 [P] Update `README.md`

---

## Phase 6: Convergence

- [ ] T021 Fix the flaky timeout in `ui/e2e/skeleton.spec.ts` per FR-004 (partial)
