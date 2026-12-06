# Tasks: Sample Feature

## Phase 1: Setup (Shared Infrastructure)

- [ ] T001 Create the project structure per plan.md
- [ ] T002 [P] Configure linting in `just lint`

---

## Phase 2: Foundational (Blocking Prerequisites)

- [ ] T003 Add the database connection in `src/storage/db.ts`
- [ ] T004 Add the end-to-end test setup in `ui/playwright.config.ts`

**Checkpoint**: Foundation ready

---

## Phase 3: User Story 1 - Create a list (Priority: P1) 🎯 MVP

### Slice: create a list and see it after reload

- [ ] T005 [US1] Write the failing end-to-end test "create a list, reload, see it" in `ui/e2e/create-list.spec.ts`
- [ ] T006 [P] [US1] Add the `ListTitle` type in `src/domain/list.ts`
- [ ] T007 [P] [US1] Store and read a list in `src/storage/lists.ts`
- [ ] T008 [US1] Add `POST /lists` and `GET /lists/{id}` in `src/api/lists.ts`
- [ ] T009 [US1] Add the form and the list page in `ui/src/routes/`
- [ ] T010 [US1] **End to end**: run `ui/e2e/create-list.spec.ts` on the composed system; it passes

### Increment: reject a blank title; show a notice when storage is down

- [ ] T011 [US1] Write the failing end-to-end tests for both scenarios in `ui/e2e/create-list.spec.ts`
- [ ] T012 [US1] Reject a blank title in `src/domain/list.ts` and map it to 400 in `src/api/lists.ts`
- [ ] T013 [US1] Map a storage failure to 503 and show the notice in `ui/src/routes/`
- [ ] T014 [US1] **End to end**: run `ui/e2e/create-list.spec.ts`; every scenario passes

**Checkpoint**: User Story 1 works end to end

---

## Phase 4: User Story 2 - Rename a list (Priority: P2)

### Increment: rename a list; reject a stale rename

- [ ] T015 [US2] Write the failing end-to-end tests in `ui/e2e/rename-list.spec.ts`
- [ ] T016 [US2] Add `PUT /lists/{id}/title` with a version check in `src/api/lists.ts`
- [ ] T017 [US2] Add the rename form in `ui/src/routes/`
- [ ] T018 [US2] **End to end**: run `ui/e2e/rename-list.spec.ts`; every scenario passes

**Checkpoint**: User Stories 1 and 2 work end to end

---

## Phase 5: Polish & Cross-Cutting Concerns

- [ ] T019 [P] Update `README.md`

---

## Phase 6: Convergence

- [ ] T020 Add the missing 413 test per FR-009 (missing)
