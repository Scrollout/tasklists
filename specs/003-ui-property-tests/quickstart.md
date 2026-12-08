# Quickstart: UI Property-Based Tests

Validation guide for `003-ui-property-tests`. It shows each story working end to end.
Details: [data-model.md](data-model.md) (properties, models, planted bugs) and
[contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md).

## Prerequisites

- Node per `ui/package.json` `engines`; `npm ci` and `npm run generate` in `ui/`
- `$HOME/.cargo/bin` on `PATH` for `just`

## 1. All tests pass, twice, with the same inputs (US1 #8, SC-003)

```bash
cd ui && npx vitest run && npx vitest run
```

Expect: both runs pass with the same test count. `us1_08` confirms the fixed seed.

## 2. Failed saves always show a catalog message (US1, P1)

```bash
cd ui && npx vitest run tests/failure.property.test.ts tests/failure.test.ts
```

Expect: UP-1 to UP-6 pass, and the example tests `us1_04` to `us1_07` pass.

To see a failure report: temporarily make `writeFailureMessage` return `''` for `list-full`
(PB-1). Expect:
- the run fails
- the error names `seed`, `path`, and a counterexample with slug `list-full`
- a second run prints the same counterexample (US1 #9)

Revert the change.

## 3. Remembered lists, late responses, forms (US2–US4)

```bash
cd ui && npx vitest run tests/your-lists.property.test.ts tests/ListPage.scheduler.test.ts \
  tests/TitleForm.model.test.ts tests/TaskItem.model.test.ts
```

Expect: UP-7 to UP-14 pass.

## 4. Planted bugs are caught (US1 #13, SC-002)

```bash
just test-ui-planted
```

Expect: one `rejected (…)` line for each of PB-1 to PB-6, and exit 0.

To check the gate fails: weaken the tests locally so PB-2 goes unnoticed. Remove the uniqueness
assertions of both UP-7 and UP-8: UP-8 alone still catches PB-2. Expect
`ACCEPTED — the check of UP-7 …` and a non-zero exit. Revert the change.

## 5. Gate parity, guards, and time (US1 #11–12, SC-004, SC-005)

```bash
just lint            # gate 1: Knip, Trivy (fast-check and pure-rand are MIT), repo checks
just test            # gates 2–3: ends with npm test and just test-ui-planted
```

Expect:
- both pass
- `npx vitest run` takes at most 19.2 s (4.2 s baseline + 15 s)
- `just test-ui-planted` takes at most 30 s
- `grep -r "fast-check" ui/src` finds nothing

## 6. List users see no change outside C-1 to C-4 (SC-005)

```bash
just build && just e2e
```

Expect: the feature 001 end-to-end suite passes unchanged.

## Scenario map

Every acceptance scenario of [spec.md](spec.md) and the test that checks it (constitution
Principle III). Files are under `ui/tests/`.

| Scenario | Test | File |
|----------|------|------|
| US1 #1 | `us1_01 any failed save shows a catalog message` (UP-1); `us1_01 generated failed responses include every kind` | `failure.property.test.ts` |
| US1 #2 | `us1_02 a save without a response shows that saving failed` (UP-2) | `failure.property.test.ts` |
| US1 #2 | `shows "saving failed" on a network failure and keeps the text` (001; text kept, submit again) | `AddTaskForm.test.ts`, `CreateListForm.test.ts` |
| US1 #3 | `us1_03 a timeout or server error without a known problem type shows that saving failed` (UP-2) | `failure.property.test.ts` |
| US1 #4 | `us1_04 a "too long" error without a valid limit shows the field's own limit` (UP-3) | `failure.property.test.ts` |
| US1 #5 | `us1_05 a "rate limited" problem without a valid wait asks to wait 1 second` (UP-4) | `failure.property.test.ts` |
| US1 #6 | `us1_06 the body's status never changes the message` (UP-5) | `failure.property.test.ts` |
| US1 #7 | `us1_07 a "task changed" problem with an invalid current task carries no current task` (UP-6) | `failure.property.test.ts` |
| US1 #8 | `us1_08 every run uses the fixed seed`; step 1 above (two runs, same report) | `failure.property.test.ts` |
| US1 #9 | `us1_09 a failure names the seed and the shortest failing input, and replays the same` | `failure.property.test.ts` |
| US1 #10 | `us1_04` to `us1_07` example tests (shortest failing inputs of C-1 to C-4) | `failure.test.ts` |
| US1 #11 | `us1_11 a fetch without a test stub is recorded, so the test fails`; the fetch guard in `setup.ts`; in-memory `Storage` in `your-lists.property.test.ts` | `failure.property.test.ts` |
| US1 #12 | `us1_12_fast_check_is_a_dev_dependency_only`, `us1_12_ui_src_never_imports_fast_check`; `just test` runs `npm test`; `just lint` runs Trivy | `repo/property-tests.test.ts` |
| US1 #13 | `us1_13_every_planted_patch_has_a_header_naming_a_test_file`; `us1_13_caught_bug_exits_1`, `us1_13_missed_bug_exits_0`, `us1_13_missing_test_file_exits_2`; `just test-ui-planted` | `repo/property-tests.test.ts`, `repo/ui-planted-check.test.ts` |
| US2 #1 | `us2_01 any stored text loads as at most 50 valid lists, each once, or as unavailable` (UP-7) | `your-lists.property.test.ts` |
| US2 #2 | `us2_02 a mixed stored array loads as its first 50 valid lists, first of each ID, in order` (UP-8) | `your-lists.property.test.ts` |
| US2 #3 | `us2_03 any sequence of creating, opening, and loading lists matches the model` (UP-9) | `your-lists.property.test.ts` |
| US2 #4 | `us2_04 storage that fails at any call never stops loading or remembering` (UP-10) | `your-lists.property.test.ts` |
| US2 #4 | `creates the list when the browser does not allow storage (FR-029)`; `shows the list when the browser does not allow storage (FR-029)`; `is hidden when the browser does not allow storage (FR-029)` (001) | `CreateListForm.test.ts`, `ListPage.test.ts`, `YourLists.test.ts` |
| US3 #1, #2 | `us3_01 the page shows the outcome of the list opened last, for any order of responses` (UP-11) | `ListPage.scheduler.test.ts` |
| US3 #3 | `us3_03 every task returned to the page shows once, in stored order, with the status of the newest version System returned` (UP-12); example tests `keeps the newer status when an older status response arrives after a reload`, `shows an added task once when its response arrives after a reload`, `never shows a task of the list the user left when its … response arrives late`, and `keeps a changed status when a reload answered before the change arrives after it` (FR-011) | `ListPage.scheduler.test.ts`, `ListPage.test.ts` |
| US4 #1–3 | `us4_01 any sequence of typing, submitting, and replies matches the form model` (UP-13) | `TitleForm.model.test.ts` |
| US4 #4–7 | `us4_04 any sequence of clicks, retries, and replies matches the task model` (UP-14) | `TaskItem.model.test.ts` |
