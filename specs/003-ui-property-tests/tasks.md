---

description: "Task list for feature 003-ui-property-tests"
---

# Tasks: UI Property-Based Tests

**Input**: Design documents from `/specs/003-ui-property-tests/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Required; this feature is tests.
- Constitution III: each acceptance scenario maps to an automated check named after it
  (map: T036).
- A property over existing code is red-checked against its planted bug: the planted bug MUST
  make it fail before the task is done.
- Each product change (C-1 to C-4) starts as a failing example test built from the shortest
  failing input its property finds (FR-011).
- Repo checks are Vitest tests in `ui/tests/repo/`, written first and failing first.

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US4)

## Path Conventions

- **UI code and tests**: in `ui/`.
- **Generators**: in `ui/tests/arbitraries.ts` (research R4).
- **Repo checks**: in `ui/tests/repo/`, run by `just repo-checks` inside `just lint`.
- **Scripts**: in `scripts/`.
- Layout: [plan.md](plan.md#source-code-repository-root).
- Start each shell with `export PATH="$HOME/.cargo/bin:$PATH"`.
- Run UI tests with `cd ui && npx vitest run <file>`.
- **Naming**: name tests after their scenario (e.g. `us1_01 any failed save shows a catalog
  message`).
- **Numbers**: give every number in a test a name (`@typescript-eslint/no-magic-numbers`).
- **Patch files**: make each `ui/tests/planted/*.patch` with `git diff -- <file>` after the
  edit. Prepend the header from
  [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#patch-file), then restore the file
  with `git checkout -- <file>`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The dependency, the fixed seed, the fetch guard, and the generators P1 needs

- [ ] T001 Add `fast-check` `^4.11.0` to `devDependencies` in `ui/package.json` with `cd ui && npm install --save-dev fast-check@^4.11.0`, updating `ui/package-lock.json` (research R1)
- [ ] T002 Create `ui/tests/arbitraries.ts` with `PROPERTY_SEED` (a named constant) and the P1 generators from [data-model.md](data-model.md#generators-uitestsarbitrariests):
  - `aTaskArb` and `anInvalidTaskArb`: bounds per research R6
  - `aProblemBodyArb`: one body shape per slug in `PROBLEM_SLUGS`
  - `aFailedResponseArb`: status 400–599; body is a valid problem, a problem with broken fields, any JSON, text, or empty

  Use `ui/src/lib/generated/limits.ts` and `ui/src/lib/generated/problems.ts`, never literals (research R4, Principle IX).
- [ ] T003 In `ui/tests/setup.ts`: call `fc.configureGlobal({ seed: PROPERTY_SEED })`. Install a default `fetch` stub before each test that records calls; fail the test in `afterEach` if the stub recorded any. Export a way to read and clear the recorded calls from `ui/tests/helpers.ts` (research R2, R11).
- [ ] T004 Run `cd ui && npx vitest run`: the 93 existing tests still pass. If one fails because it calls `fetch` without a stub, give that test a stub; do not weaken the guard. Run `just lint`: Knip, Trivy (`fast-check`, `pure-rand`: MIT) and the type-checked ESLint pass (FR-013).

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The planted-bug re-check for UI tests. Every story adds a planted bug, so this
blocks all stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T005 Write `ui/tests/repo/ui-planted-check.test.ts` first, with tests `us1_13_caught_bug_exits_1`, `us1_13_missed_bug_exits_0` and `us1_13_missing_test_file_exits_2`, per [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#repo-checks-uitestsrepo):
  - Each test runs `scripts/ui-planted-check.sh` in a temporary worktree of `HEAD`.
  - The worktree holds a probe source file and a probe test that a probe patch breaks or does not notice.
  - Confirm all three tests fail because the script is missing (spec US1 #13, FR-014).
- [ ] T006 Write `scripts/ui-planted-check.sh <test file> [<module>]` per [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#scriptsui-planted-checksh-test-file-module):
  - link `ui/node_modules` from the main worktree (`git rev-parse --git-common-dir`)
  - copy `ui/src/lib/generated/` and `ui/src/lib/paraglide/`
  - run `npx vitest run tests/<test file> --reporter=json --outputFile=<scratch>`
  - exit 1, 0 or 2 as the contract states, printing the first failing test name on exit 1

  The `us1_13_*` tests pass; `just shellcheck` passes (research R9).
- [ ] T007 Add one assertion first to `ui/tests/repo/planted-runner.test.ts`: the ACCEPTED line reads "the check of"; confirm it fails. Then, in `scripts/check-planted-bugs.sh`, change the two messages "the proof of" → "the check of" and "the proof check did not run" → "the check did not run", and update the header comment to name the UI use. `ui/tests/repo/planted-runner.test.ts` still passes (research R9).
- [ ] T008 Add recipe `test-ui-planted` to `justfile` (`PLANTED_DIR=ui/tests/planted PROOF_CMD=scripts/ui-planted-check.sh scripts/check-planted-bugs.sh`) and call it at the end of recipe `test`, after `cd ui && npm test` (in a subshell, so the working folder stays the repo root). Create `ui/tests/planted/` (research R10, FR-013).
- [ ] T009 Write `ui/tests/repo/property-tests.test.ts`:
  - `us1_12_fast_check_is_a_dev_dependency_only`
  - `us1_12_ui_src_never_imports_fast_check`
  - `us1_13_every_planted_patch_has_a_header_naming_a_test_file`, per [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#patch-file)

  Red-check the import test by adding `import fc from 'fast-check'` to one `ui/src` file for one run; revert. `just lint` passes (spec US1 #12, SC-005).

**Checkpoint**: `just test-ui-planted` runs and reports "no patches"; `just lint` and `cd ui && npx vitest run` pass

---

## Phase 3: User Story 1 - A failed save always shows a message the user can act on (Priority: P1) 🎯 MVP

**Goal**: Every failed save shows a catalog message for any response, and the tool chain is
deterministic, reports shrunk failures, and re-checks a planted bug

**Independent Test**: `cd ui && npx vitest run tests/failure.property.test.ts tests/failure.test.ts`
passes; `just test-ui-planted` reports PB-1 rejected

### Tests for User Story 1 ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T010 [US1] Write `ui/tests/failure.property.test.ts` with the tool-chain checks from [data-model.md](data-model.md#example-tests-and-checks-not-generated); they pass now:
  - `us1_08` checks that `fc.readConfigureGlobal().seed` equals `PROPERTY_SEED` (FR-009)
  - `us1_09` runs `fc.check` on a known-false property and asserts the report holds the seed and a shrunk counterexample; a second `fc.check` gives the same counterexample (FR-010)
  - `us1_11` calls `fetch` without a stub and asserts the guard recorded the call, then clears the record (FR-012)

  Red-check each, one run at a time, then revert: `us1_08` with the `configureGlobal` call removed from `ui/tests/setup.ts`; `us1_11` with the guard's recorder made a no-op (the stub stays in place, so no real `fetch` runs; FR-012). Record both red results in this task's notes (Principle III).
- [ ] T011 [US1] Add UP-1 and UP-2 to `ui/tests/failure.property.test.ts`, per [data-model.md](data-model.md#properties):
  - use `stubFetch` or `stubFetchNetworkFailure`, call `addTask`, then `writeFailureMessage`
  - build the catalog set with `m.*` (research R5)
  - also assert the message never contains `undefined`, `NaN` or `[object`
  - add `us1_01 generated failed responses include every kind`: with the fixed seed, `fc.sample(aFailedResponseArb, …)` (sample size as a named constant) contains every slug in `PROBLEM_SLUGS`, an unknown problem type, a body that is not a problem, and an empty body; UP-2 covers no response (SC-001)

  Run it and record the shrunk counterexample of every failure in this task's notes (spec US1 #1–3, FR-001).
- [ ] T012 [US1] Add UP-3 to UP-6 to `ui/tests/failure.property.test.ts`, per [data-model.md](data-model.md#properties) (spec US1 #4–7, FR-002 to FR-005):
  - UP-3: an invalid `limit` → the field's limit
  - UP-4: an invalid `retryAfterSeconds` → 1 s
  - UP-5: changing the body's `status` does not change the message
  - UP-6: a `currentTask` from `anInvalidTaskArb` → `ApiResult` without `currentTask`

  Confirm each fails on the current code and record its shrunk counterexample in this task's notes (FR-010).
- [ ] T013 [US1] Write `ui/tests/failure.test.ts` with example tests `us1_04` to `us1_07`. Each uses the shortest failing input recorded in T011/T012 for C-1 to C-4 ([data-model.md](data-model.md#product-changes-c-1-to-c-4)), built with `ui/tests/builders.ts`. `us1_07` renders `TaskItem` and asserts no retry and `m.task_changed_reload()`. Confirm all four fail (spec US1 #4–7, #10, FR-011).

### Implementation for User Story 1

- [ ] T014 [US1] C-1 and C-2 in `ui/src/lib/failure.ts`: use `error.limit` only if it is a positive integer, else `titleMax`; use `retryAfterSeconds` only if it is a positive integer, else `FALLBACK_WAIT_SECONDS`. `us1_04`, `us1_05`, UP-3 and UP-4 pass (FR-002, FR-003).
- [ ] T015 [US1] C-3 and C-4 in `ui/src/lib/api/client.ts` `toProblem`:
  - take `status` from `response.status` only
  - keep `currentTask` only if it matches the `Task` bounds of research R6: UUID `id` and `listId`, non-empty `title`, integer `position` from 1 to `MAX_TASKS`, `status` `open` or `done`, integer `version` ≥ 1

  `us1_06`, `us1_07`, UP-5 and UP-6 pass; the existing `TaskItem.test.ts` and `ListPage.test.ts` still pass (FR-004, FR-005).
- [ ] T016 [US1] Run `cd ui && npx vitest run tests/failure.property.test.ts`: UP-1 to UP-6 pass. Any remaining failure is a defect: add its shrunk input as an example test in `ui/tests/failure.test.ts` first, then fix it (FR-011).
- [ ] T017 [US1] Create planted bug PB-1, `ui/tests/planted/up1-list-full-empty-message.patch`, per [data-model.md](data-model.md#planted-bugs-uitestsplanted): `writeFailureMessage` returns `''` for `list-full`. Header: `# UP-1 · failure.property.test.ts · 003 FR-001: list-full shows an empty message`. `just test-ui-planted` reports it rejected; the header check of T009 passes (FR-014).

**Checkpoint**: US1 done. Failed saves always show a catalog message, and the tool chain is in
place end to end: seed, guard, shrinking, planted re-check in gates 2–3.

---

## Phase 4: User Story 2 - Remembered lists survive any stored data (Priority: P2)

**Goal**: "Your lists" works for any stored value and any sequence of creating and opening lists

**Independent Test**: `cd ui && npx vitest run tests/your-lists.property.test.ts` passes;
`just test-ui-planted` reports PB-2 rejected

- [ ] T018 [P] [US2] Add `aRememberedListArb` and `aStoredTextArb` to `ui/tests/arbitraries.ts`:
  - stored text kinds: a valid array, an array mixing valid and invalid entries, non-array JSON, and non-JSON
  - include arrays longer than `MAX_REMEMBERED_LISTS`, and repeated IDs

  Add `memoryStorage()` and `storageFailingAt(n)` to `ui/tests/helpers.ts`. `storageFailingAt(n)` throws on its *n*-th call, as `throwingStorage` does (research R4, R11).
- [ ] T019 [US2] Write `ui/tests/your-lists.property.test.ts` with UP-7, UP-8 and UP-10, per [data-model.md](data-model.md#properties), passing `memoryStorage()` or `storageFailingAt(n)` to `loadYourLists` and `rememberList` (spec US2 #1, #2, #4; FR-006).
- [ ] T020 [US2] Add UP-9 to `ui/tests/your-lists.property.test.ts`: `fc.commands` with `fc.modelRun`, commands `Remember(list)` and `Load`, against the model in [data-model.md](data-model.md#models) (remembered lists) (spec US2 #3, FR-006).
- [ ] T021 [US2] Create planted bug PB-2, `ui/tests/planted/up7-keeps-repeated-list.patch`: `parse` in `ui/src/lib/your-lists.ts` drops the `seen.has(entry.id)` check. Header: `# UP-7 · your-lists.property.test.ts · 003 FR-006: parse keeps a repeated list`. `just test-ui-planted` reports it rejected (FR-014).

**Checkpoint**: US2 done

---

## Phase 5: User Story 3 - Late responses never show the wrong list or lose a task (Priority: P3)

**Goal**: The list page shows the last requested load and keeps every task once, in stored order,
with its last stored status, for every order of responses

**Independent Test**: `cd ui && npx vitest run tests/ListPage.scheduler.test.ts` passes;
`just test-ui-planted` reports PB-3 and PB-4 rejected

- [ ] T022 [P] [US3] Add `aListArb` to `ui/tests/arbitraries.ts`: a valid `TaskList` with 0 to `MAX_TASKS` tasks at positions 1..n ([data-model.md](data-model.md#generators-uitestsarbitrariests)) (research R4).
- [ ] T023 [US3] Write `ui/tests/ListPage.scheduler.test.ts` with UP-11, per [data-model.md](data-model.md#properties):
  - generate 2–4 list IDs, each with an outcome: ok, 404 `list-not-found`, 400 `malformed-request`, 500, or no response
  - wrap each stubbed reply in `s.schedule(...)` and navigate through `page.params.listId` with `flushSync`
  - finish with `await s.waitIdle(act)`, where `act` runs the step and then `flushSync()`
  - assert the page shows the outcome of the last ID

  Spec US3 #1–2, FR-007, research R7.
- [ ] T024 [US3] Add UP-12 to `ui/tests/ListPage.scheduler.test.ts`:
  - an in-memory fake server inside the test stores tasks and advances versions
  - it answers a stale version with `412 task-changed` plus `currentTask`, and appends added tasks
  - generate status clicks on tasks and task additions; deliver replies through the scheduler
  - assert each stored task shows once, ordered by `position`, with the server's last stored status

  Spec US3 #3, FR-007, research R7.
- [ ] T025 [US3] Create planted bugs PB-3, `ui/tests/planted/up11-shows-stale-load.patch` (the list page drops `if (thisLoad !== latestLoad) return;`), and PB-4, `ui/tests/planted/up12-duplicates-changed-task.patch` (`replaceTask` appends instead of replacing). Both patch `ui/src/routes/lists/[listId]/+page.svelte`; headers per [data-model.md](data-model.md#planted-bugs-uitestsplanted). `just test-ui-planted` reports both rejected (FR-014).

**Checkpoint**: US3 done

---

## Phase 6: User Story 4 - Forms and task status keep their rules for any sequence of actions (Priority: P4)

**Goal**: `TitleForm` and `TaskItem` match their models after every step of any generated
sequence

**Independent Test**: `cd ui && npx vitest run tests/TitleForm.model.test.ts tests/TaskItem.model.test.ts`
passes; `just test-ui-planted` reports PB-5 and PB-6 rejected

- [ ] T026 [P] [US4] Add `aTitleTextArb` to `ui/tests/arbitraries.ts`: field text that includes blank text and the grapheme edge cases of `ui/tests/builders.ts` (research R4).
- [ ] T027 [US4] Write `ui/tests/TitleForm.model.test.ts` with UP-13 (spec US4 #1–3, FR-008):
  - render `TitleForm` with a `send` stub that records `(title, key)` and returns promises the test settles
  - use `fc.commands` + `fc.asyncModelRun` with commands `Type(t)`, `Submit` and `Settle(saved | rejected | failed | lost)`
  - check the model in [data-model.md](data-model.md#models) after every step, using its fields `TitleForm.text`, `TitleForm.inFlight`, `TitleForm.failedText` and `TitleForm.lastKey`
  - change input values with `fireEvent` (research R8)
- [ ] T028 [US4] Write `ui/tests/TaskItem.model.test.ts` with UP-14 (spec US4 #4–7, FR-008):
  - render `TaskItem` behind `stubFetch` with deferred replies, calling `rerender` on `onChanged`
  - use commands `Click`, `Retry` and `Settle(stored | not-found | changed + current | changed, no current | failed)`
  - check the model in [data-model.md](data-model.md#models) after every step, using its fields `TaskItem.stored`, `TaskItem.pending`, `TaskItem.retry` and `TaskItem.notice`

  If `rerender` cannot feed `onChanged` back: add a harness component under `ui/tests/` and note why (research R8).
- [ ] T029 [US4] Create planted bugs PB-5, `ui/tests/planted/up13-new-key-after-failure.patch` (`Submission.keyFor` in `ui/src/lib/submission.ts` returns a new key on every call), and PB-6, `ui/tests/planted/up14-retry-after-not-found.patch` (`TaskItem` in `ui/src/lib/components/TaskItem.svelte` offers a retry after `task-not-found`). Headers per [data-model.md](data-model.md#planted-bugs-uitestsplanted). `just test-ui-planted` reports both rejected (FR-014).

**Checkpoint**: US4 done. Every property has a planted bug: 6 patches, all rejected.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Time budgets, docs, the scenario map, and full validation

- [ ] T030 Measure SC-004 on a clean checkout. Record the numbers in this task's notes:
  - `cd ui && npx vitest run` must take ≤ 19.2 s (Vitest duration)
  - `just test-ui-planted` must take ≤ 30 s (wall time)
  - If a limit is broken: lower the run count of the slowest property with a named constant and a comment citing the measurement (research R3, R10).
- [ ] T031 [P] Update `AGENTS.md` CI section:
  - Gates 2–3 also run `just test-ui-planted`, which re-checks `ui/tests/planted/*.patch` through `scripts/check-planted-bugs.sh` and `scripts/ui-planted-check.sh`.
  - If a property fails: replay it locally with the reported `seed` and `path` plus `endOnFailure: true`; never commit a replay.
  - If a code change stops a planted patch from applying: regenerate the patch.
- [ ] T032 Run `just lint`: gate 1 passes, including ShellCheck on `scripts/ui-planted-check.sh`, Knip, Trivy and the repo checks (FR-013).
- [ ] T033 Run `just test`: gates 2–3 pass, ending with `just test-ui-planted` reporting PB-1 to PB-6 rejected (SC-002).
- [ ] T034 Run `cd ui && npx vitest run` twice and compare the reports: same tests, same results (SC-003, US1 #8).
- [ ] T035 Run `just build && just e2e`: the feature 001 end-to-end suite passes unchanged (SC-005).
- [ ] T036 Add a "Scenario map" section to `specs/003-ui-property-tests/quickstart.md` mapping every acceptance scenario (US1 #1–13, US2 #1–4, US3 #1–3, US4 #1–7) to its test name and file (Principle III). Map US1 #2 to UP-2 (message) and to the 001 example tests "shows "saving failed" on a network failure and keeps the text" in `ui/tests/AddTaskForm.test.ts` and `ui/tests/CreateListForm.test.ts` (text kept, submit again). Map US2 #4 to UP-10 and the three 001 denied-storage tests named under UP-10 in data-model.md. Then run every step of `quickstart.md`.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies
- **Foundational (Phase 2)**: depends on Setup; blocks all user stories (each adds a planted bug)
- **US1 (Phase 3)**: depends on Foundational
- **US2, US3, US4 (Phases 4–6)**: depend on Foundational only; independent of US1 and of each
  other
- **Polish (Phase 7)**: depends on every story in scope

### Within Each Story

- Generators → property (fails on its planted bug, or on the current code for C-1 to C-4) →
  product change if any → planted patch
- US1: T010 → T011 → T012 → T013 (red) → T014, T015 (green) → T016 → T017

### Task Dependencies

- T001 → T002 → T003 → T004
- T005 → T006 → T007 → T008 → T009
- T017, T021, T025 and T029 each need T008 (runner wired) and T009 (header check)
- T030 needs T017, T021, T025 and T029 (all 6 patches present)

### Parallel Opportunities

- T018, T022 and T026 all edit `ui/tests/arbitraries.ts`. They are [P] only against tasks in
  other files. If more than one story runs at once: add the three generators one after another.
- After Phase 2, US2, US3 and US4 can run in parallel with US1. Their test files differ, but every
  planted patch task (T021, T025, T029) re-runs the whole `just test-ui-planted`.
- T031 (`AGENTS.md`) can run alongside T032–T035.

---

## Parallel Example: User Story 2 alongside User Story 3

```bash
# After Phase 2:
Task: "T018 Add aRememberedListArb, aStoredTextArb, memoryStorage, storageFailingAt"
# then, once T018 has saved ui/tests/arbitraries.ts:
Task: "T022 Add aListArb to ui/tests/arbitraries.ts"
# then in parallel, different files:
Task: "T019 Write ui/tests/your-lists.property.test.ts with UP-7, UP-8, UP-10"
Task: "T023 Write ui/tests/ListPage.scheduler.test.ts with UP-11"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1: dependency, seed, guard, P1 generators
2. Phase 2: planted-bug re-check for UI tests
3. Phase 3: failed-save properties, C-1 to C-4, PB-1
4. **STOP and VALIDATE**: quickstart steps 1, 2, 4 and 5

### Incremental Delivery

1. Setup + Foundational → the tool chain runs with no properties
2. US1 → failed saves covered, 4 fixes shipped (MVP)
3. US2 → remembered lists
4. US3 → out-of-order responses
5. US4 → model-based tests of the forms and task status

---

## Notes

- [P] tasks = different files, no dependencies
- After each task: record evidence in an indented `Notes:` line under it (red result, shrunk
  counterexample, timings), as in feature 002
- Commit only on the maintainer's explicit word
- Avoid: literals in tests (use `ui/tests/arbitraries.ts` and `ui/tests/builders.ts`), and
  `userEvent` in model-based tests (research R8)
