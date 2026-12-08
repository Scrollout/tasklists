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

- [x] T001 Add `fast-check` `^4.11.0` to `devDependencies` in `ui/package.json` with `cd ui && npm install --save-dev fast-check@^4.11.0`, updating `ui/package-lock.json` (research R1)
  Notes: Installed `fast-check` 4.11.0 (lockfile adds `fast-check` 4.11.0 and `pure-rand` 8.4.2, both MIT, `dev: true`). `npm` warned that `lefthook` has an install script not covered by `allowScripts`; pre-existing, unrelated.
- [x] T002 Create `ui/tests/arbitraries.ts` with `PROPERTY_SEED` (a named constant) and the P1 generators from [data-model.md](data-model.md#generators-uitestsarbitrariests):
  - `aTaskArb` and `anInvalidTaskArb`: bounds per research R6
  - `aProblemBodyArb`: one body shape per slug in `PROBLEM_SLUGS`
  - `aFailedResponseArb`: status 400–599; body is a valid problem, a problem with broken fields, any JSON, text, or empty

  Use `ui/src/lib/generated/limits.ts` and `ui/src/lib/generated/problems.ts`, never literals (research R4, Principle IX).
  Notes: `ui/tests/arbitraries.ts`: `PROPERTY_SEED = 20_261_206`, `FIRST_ERROR_STATUS` (`HTTP_STATUS.badRequest`), `LAST_ERROR_STATUS = 599`, `aTaskArb`, `aNotPositiveIntegerArb`, `anInvalidTaskArb` (one field missing, one field broken, or an array), `aProblemBodyArb`, `aFailedResponseArb` (kinds `problem`, `broken-problem`, `json`, `text`, `empty`) and `responseOf`. Titles use `fc.string({ unit: "grapheme" })`; `version` uses the `fc.integer` default maximum (2147483647), so no literal.
- [x] T003 In `ui/tests/setup.ts`: call `fc.configureGlobal({ seed: PROPERTY_SEED })`. Install a default `fetch` stub before each test that records calls; fail the test in `afterEach` if the stub recorded any. Export a way to read and clear the recorded calls from `ui/tests/helpers.ts` (research R2, R11).
  Notes: Guard lives in `ui/tests/helpers.ts` (`installFetchGuard`, `unstubbedFetchCalls`, `clearUnstubbedFetchCalls`); `ui/tests/setup.ts` installs it in `beforeEach`, and `afterEach` throws if it recorded a call (after `vi.unstubAllGlobals`/`restoreAllMocks`).
- [x] T004 Run `cd ui && npx vitest run`: the 93 existing tests still pass. If one fails because it calls `fetch` without a stub, give that test a stub; do not weaken the guard. Run `just lint`: Knip, Trivy (`fast-check`, `pure-rand`: MIT) and the type-checked ESLint pass (FR-013).
  Notes: `npx vitest run`: 10 files, 93 tests passed (3.53 s); no existing test called `fetch` unstubbed. `just lint`: ESLint (after removing one unnecessary `as unknown`), Prettier, `svelte-check` (0 errors) and `just trivy-ui` (exit 0; licenses clean) pass. Knip fails with 8 unused exports and 1 unused type in `ui/tests/arbitraries.ts`, all consumed by T010–T012; re-run `just lint` there. Knip also prints a pre-existing hint ("lefthook: Remove from knip.jsonc → ignoreDependencies").

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The planted-bug re-check for UI tests. Every story adds a planted bug, so this
blocks all stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T005 Write `ui/tests/repo/ui-planted-check.test.ts` first, with tests `us1_13_caught_bug_exits_1`, `us1_13_missed_bug_exits_0` and `us1_13_missing_test_file_exits_2`, per [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#repo-checks-uitestsrepo):
  - Each test runs `scripts/ui-planted-check.sh` in a temporary worktree of `HEAD`.
  - The worktree holds a probe source file and a probe test that a probe patch breaks or does not notice.
  - Confirm all three tests fail because the script is missing (spec US1 #13, FR-014).
  Notes: Red: all three tests failed with `bash: …/scripts/ui-planted-check.sh: No such file or directory` (exit 127). Each test makes its own worktree of `HEAD` under the OS temp folder and writes the probe source and probe test into it (no patch file needed: the written source stands for the patched state). Isolation fix: the new worktree raced the whole-list `git worktree list` check of `planted-runner.test.ts` (Vitest runs repo files in parallel; `expected … to be …` with `/tmp/ui-planted-…` listed). That check now compares only worktrees under `target/planted/`, the runner's own; repo checks 45/45 pass three runs in a row.
- [x] T006 Write `scripts/ui-planted-check.sh <test file> [<module>]` per [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#scriptsui-planted-checksh-test-file-module):
  - link `ui/node_modules` from the main worktree (`git rev-parse --git-common-dir`)
  - copy `ui/src/lib/generated/` and `ui/src/lib/paraglide/`
  - run `npx vitest run tests/<test file> --reporter=json --outputFile=<scratch>`
  - exit 1, 0 or 2 as the contract states, printing the first failing test name on exit 1

  The `us1_13_*` tests pass; `just shellcheck` passes (research R9).
  Notes: Green: 3 passed (7.6 s). **Deviation (documented fallback, research R9 / analysis U2)**: the symlinked `node_modules` failed, every run exited 2 with `Cannot find module '/@fs/home/marius/my-project/ui/node_modules/@testing-library/svelte/src/vitest.js'` (Vite resolves the link to the main worktree, outside the worktree root). The script now copies `ui/node_modules` with `cp -a --reflink=auto` once per worktree: 488 MB, 4.3 s here (no reflink on this file system). Report parsing uses `node` on the Vitest JSON report (`testResults[].assertionResults[]`, `numTotalTests`), no Python. ShellCheck: fixed one SC2312 (split `git rev-parse` out of `dirname`); `just shellcheck` passes.
- [x] T007 Add one assertion first to `ui/tests/repo/planted-runner.test.ts`: the ACCEPTED line reads "the check of"; confirm it fails. Then, in `scripts/check-planted-bugs.sh`, change the two messages "the proof of" → "the check of" and "the proof check did not run" → "the check did not run", and update the header comment to name the UI use. `ui/tests/repo/planted-runner.test.ts` still passes (research R9).
  Notes: Red: the new assertion in `us1_07_accepted_planted_bug_fails_gate_10` failed (`expected 'planted us1_07-probe-accepted.patch: …' to match /ACCEPTED — the check of PR-9 \(Probe:…/`). Green: `planted-runner.test.ts` 5 passed. The two strings appear twice each in the runner (grouped Verus path and `PROOF_CMD` path); all four changed. Header comment names the UI use. Also updated the documented failure line in `proofs/README.md` (a `proofs/**` change, so gate 10 runs on this branch). `specs/002-proved-domain/contracts/just-verify.md` keeps the old wording as a record of feature 002.
- [x] T008 Add recipe `test-ui-planted` to `justfile` (`PLANTED_DIR=ui/tests/planted PROOF_CMD=scripts/ui-planted-check.sh scripts/check-planted-bugs.sh`) and call it at the end of recipe `test`, after `cd ui && npm test` (in a subshell, so the working folder stays the repo root). Create `ui/tests/planted/` (research R10, FR-013).
  Notes: Recipe `test-ui-planted` added; `test` now ends with `(cd ui && npm test)` then `just test-ui-planted`. `ui/tests/planted/` exists locally but holds no file yet, so git does not track it until T017 adds PB-1. With no patches: `check-planted-bugs: no patches in ui/tests/planted; nothing to re-check`, exit 0. `just shellcheck` passes.
- [x] T009 Write `ui/tests/repo/property-tests.test.ts`:
  - `us1_12_fast_check_is_a_dev_dependency_only`
  - `us1_12_ui_src_never_imports_fast_check`
  - `us1_13_every_planted_patch_has_a_header_naming_a_test_file`, per [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md#patch-file)

  Red-check the import test by adding `import fc from 'fast-check'` to one `ui/src` file for one run; revert. `just lint` passes (spec US1 #12, SC-005).
  Notes: Green: 3 passed. Red-check: with `import fc from 'fast-check'` added to `ui/src/lib/locale.ts` for one run, `us1_12_ui_src_never_imports_fast_check` failed (`expected [ 'src/lib/locale.ts' ] to deeply equal []`); reverted (no diff). The header test also checks that a patch changes exactly one file under `ui/src/` (contract). ESLint, Prettier and `just repo-checks` (11 files, 45 tests) pass; full `just lint` waits on the Knip finding of T004, re-run after T012.

**Checkpoint**: `just test-ui-planted` runs and reports "no patches"; `just lint` and `cd ui && npx vitest run` pass

---

## Phase 3: User Story 1 - A failed save always shows a message the user can act on (Priority: P1) 🎯 MVP

**Goal**: Every failed save shows a catalog message for any response, and the tool chain is
deterministic, reports shrunk failures, and re-checks a planted bug

**Independent Test**: `cd ui && npx vitest run tests/failure.property.test.ts tests/failure.test.ts`
passes; `just test-ui-planted` reports PB-1 rejected

### Tests for User Story 1 ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [x] T010 [US1] Write `ui/tests/failure.property.test.ts` with the tool-chain checks from [data-model.md](data-model.md#example-tests-and-checks-not-generated); they pass now:
  - `us1_08` checks that `fc.readConfigureGlobal().seed` equals `PROPERTY_SEED` (FR-009)
  - `us1_09` runs `fc.check` on a known-false property and asserts the report holds the seed and a shrunk counterexample; a second `fc.check` gives the same counterexample (FR-010)
  - `us1_11` calls `fetch` without a stub and asserts the guard recorded the call, then clears the record (FR-012)

  Red-check each, one run at a time, then revert: `us1_08` with the `configureGlobal` call removed from `ui/tests/setup.ts`; `us1_11` with the guard's recorder made a no-op (the stub stays in place, so no real `fetch` runs; FR-012). Record both red results in this task's notes (Principle III).
  Notes: Green: 3 passed. Red `us1_08` (`configureGlobal` call removed from `setup.ts` for one run): `expected undefined to be 20261206`; `us1_09` also failed (`expected 1619673216 to be 20261206`, a random seed). Red `us1_11` (guard recorder made a no-op, stub kept, so no real `fetch`): `expected [] to deeply equal [ Array(1) ]`. Both reverted (files identical to the saved copies). `us1_09` asserts `fc.check` reports `seed` = `PROPERTY_SEED`, counterexample `[10]` (shrunk to the smallest failing value), the same counterexample and path on a second run, and that `fc.assert` throws a message holding `seed: 20261206` and `Counterexample: [10]`.
- [x] T011 [US1] Add UP-1 and UP-2 to `ui/tests/failure.property.test.ts`, per [data-model.md](data-model.md#properties):
  - use `stubFetch` or `stubFetchNetworkFailure`, call `addTask`, then `writeFailureMessage`
  - build the catalog set with `m.*` (research R5)
  - also assert the message never contains `undefined`, `NaN` or `[object`
  - add `us1_01 generated failed responses include every kind`: with the fixed seed, `fc.sample(aFailedResponseArb, …)` (sample size as a named constant) contains every slug in `PROBLEM_SLUGS`, an unknown problem type, a body that is not a problem, and an empty body; UP-2 covers no response (SC-001)

  Run it and record the shrunk counterexample of every failure in this task's notes (spec US1 #1–3, FR-001).
  Notes: Added `us1_01 generated failed responses include every kind` (SC-001; sample of 1000: passes), UP-1 as `us1_01 any failed save shows a catalog message`, and UP-2 as `us1_03 a timeout or server error without a known problem type shows that saving failed` plus `us1_02 a save without a response shows that saving failed`. On the current code: UP-2 (both) pass; UP-1 fails after 8 tests, seed 20261206, shrunk 29 times, counterexample `{"kind":"broken-problem","status":400,"body":{"type":"https://tasklists.example/problems/validation-failed","title":"","errors":[{"field":"","code":"too-long","limit":0}]}}` → message `Use at most 0 characters.` (C-1). File run: 181 ms of tests.
- [x] T012 [US1] Add UP-3 to UP-6 to `ui/tests/failure.property.test.ts`, per [data-model.md](data-model.md#properties) (spec US1 #4–7, FR-002 to FR-005):
  - UP-3: an invalid `limit` → the field's limit
  - UP-4: an invalid `retryAfterSeconds` → 1 s
  - UP-5: changing the body's `status` does not change the message
  - UP-6: a `currentTask` from `anInvalidTaskArb` → `ApiResult` without `currentTask`

  Confirm each fails on the current code and record its shrunk counterexample in this task's notes (FR-010).
  Notes: Exported the branch generators from `arbitraries.ts` (`aTooLongWithoutValidLimitArb`, `aRateLimitedWithoutValidWaitArb`, `aBodyStatusArb`, `aTaskChangedWithInvalidTaskArb`, `anErrorStatusArb`) and built the broken-problem generator from them. All four fail on the current code (seed 20261206); shrunk counterexamples (task arg omitted: `{"id":"00000000-0000-1000-8000-000000000000",…}`): UP-3 `us1_04` → status 400, `{"type":"…/validation-failed","title":"","errors":[{"field":"","code":"too-long","limit":-5e-324}]}` gives `Use at most -5e-324 characters.` (C-1); UP-4 `us1_05` → status 400, `{"type":"…/rate-limited","title":"","retryAfterSeconds":-5e-324}` gives `Too many requests. Try again in -5e-324 seconds.` (C-2); UP-5 `us1_06` → HTTP 400, `{"type":"…/malformed-request","title":"","status":500}` gives "saving failed", while the same body with `status: null` gives "request rejected" (C-3); UP-6 `us1_07` → HTTP 400, `{"type":"…/task-changed","title":"","currentTask":{"listId":"00000000-0000-1000-8000-000000000000","title":"!","position":1,"status":"open","version":1}}` (no `id`) keeps `currentTask` (C-4). After the generator refactor, UP-1 now shrinks to `{"kind":"broken-problem","status":400,"body":{"type":"…/rate-limited","title":"","retryAfterSeconds":5e-324}}` (a C-2 case; the generated sequence changed with the generator structure).
- [x] T013 [US1] Write `ui/tests/failure.test.ts` with example tests `us1_04` to `us1_07`. Each uses the shortest failing input recorded in T011/T012 for C-1 to C-4 ([data-model.md](data-model.md#product-changes-c-1-to-c-4)), built with `ui/tests/builders.ts`. `us1_07` renders `TaskItem` and asserts no retry and `m.task_changed_reload()`. Confirm all four fail (spec US1 #4–7, #10, FR-011).
  Notes: Red: all four failed. `us1_04`: `expected 'Use at most -5e-324 characters.' to be 'Use at most 200 characters.'`; `us1_05`: `expected 'Too many requests. Try again in -5e-3…' to be '… 1 sec…'`; `us1_06`: `expected 'Saving failed. Your text is kept. Try…' to be 'The request was rejected. Try again.'`; `us1_07`: the reload message never appeared (`Unable to find an element with the text: This task changed, …`). Inputs: `-Number.MIN_VALUE` (= -5e-324, the shrunk value) for the limit and the wait; `malformed-request` at HTTP 400 with body status `HTTP_STATUS.internalServerError`; a `currentTask` built with `aTask` minus `id`. Built with `problemResponse` from `builders.ts`.

### Implementation for User Story 1

- [x] T014 [US1] C-1 and C-2 in `ui/src/lib/failure.ts`: use `error.limit` only if it is a positive integer, else `titleMax`; use `retryAfterSeconds` only if it is a positive integer, else `FALLBACK_WAIT_SECONDS`. `us1_04`, `us1_05`, UP-3 and UP-4 pass (FR-002, FR-003).
  Notes: Added `positiveIntegerOr(value, fallback)` in `failure.ts`, used for `error.limit` (fallback `titleMax`) and `retryAfterSeconds` (fallback `FALLBACK_WAIT_SECONDS`). Green: `us1_04`, `us1_05`, UP-3, UP-4, and UP-1 (`us1_01 any failed save …`) pass; UP-5, UP-6, `us1_06`, `us1_07` still fail as expected (C-3, C-4).
- [x] T015 [US1] C-3 and C-4 in `ui/src/lib/api/client.ts` `toProblem`:
  - take `status` from `response.status` only
  - keep `currentTask` only if it matches the `Task` bounds of research R6: UUID `id` and `listId`, non-empty `title`, integer `position` from 1 to `MAX_TASKS`, `status` `open` or `done`, integer `version` ≥ 1

  `us1_06`, `us1_07`, UP-5 and UP-6 pass; the existing `TaskItem.test.ts` and `ListPage.test.ts` still pass (FR-004, FR-005).
  Notes: `toProblem` takes `status` from `response.status` only (comment cites RFC 9457 §3.1.3) and keeps `currentTask` only if `isTask` accepts it: UUID `id`/`listId` (same pattern as `UUID` in `arbitraries.ts`), non-empty `title`, integer `position` 1..`MAX_TASKS`, `status` in `open`/`done`, integer `version` ≥ 1. Green: `failure.test.ts`, `failure.property.test.ts`, `TaskItem.test.ts`, `ListPage.test.ts` → 4 files, 42 tests pass.
- [x] T016 [US1] Run `cd ui && npx vitest run tests/failure.property.test.ts`: UP-1 to UP-6 pass. Any remaining failure is a defect: add its shrunk input as an example test in `ui/tests/failure.test.ts` first, then fix it (FR-011).
  Notes: Green: `failure.property.test.ts` 11 passed (UP-1 to UP-6 plus the tool-chain checks), tests 310 ms, file run 1.59 s. No remaining failure, so no new example test was needed.
- [x] T017 [US1] Create planted bug PB-1, `ui/tests/planted/up1-list-full-empty-message.patch`, per [data-model.md](data-model.md#planted-bugs-uitestsplanted): `writeFailureMessage` returns `''` for `list-full`. Header: `# UP-1 · failure.property.test.ts · 003 FR-001: list-full shows an empty message`. `just test-ui-planted` reports it rejected; the header check of T009 passes (FR-014).
  Notes: PB-1 created; it changes only the `list-full` case of `writeFailureMessage` to `return ''`. The hunk context includes the C-2 lines, so it applies to the working tree (the runner copies uncommitted changes into its worktrees) and to `HEAD` once T014 is committed. `just test-ui-planted`: `planted up1-list-full-empty-message.patch: rejected (… us1_01 any failed save shows a catalog message failed)`, exit 0, 4.9 s (including the `node_modules` copy). Header check of T009: 3 passed with the patch present. End of MVP: `just lint` passes (Knip: `FIRST_ERROR_STATUS`, `aNotPositiveIntegerArb`, `anInvalidTaskArb` are module-internal now, used only inside `arbitraries.ts`); `cd ui && npx vitest run` → 12 files, 108 tests, 4.7 s; `just test-ui-planted` → PB-1 rejected.

**Checkpoint**: US1 done. Failed saves always show a catalog message, and the tool chain is in
place end to end: seed, guard, shrinking, planted re-check in gates 2–3.

---

## Phase 4: User Story 2 - Remembered lists survive any stored data (Priority: P2)

**Goal**: "Your lists" works for any stored value and any sequence of creating and opening lists

**Independent Test**: `cd ui && npx vitest run tests/your-lists.property.test.ts` passes;
`just test-ui-planted` reports PB-2 rejected

- [x] T018 [P] [US2] Add `aRememberedListArb` and `aStoredTextArb` to `ui/tests/arbitraries.ts`:
  - stored text kinds: a valid array, an array mixing valid and invalid entries, non-array JSON, and non-JSON
  - include arrays longer than `MAX_REMEMBERED_LISTS`, and repeated IDs

  Add `memoryStorage()` and `storageFailingAt(n)` to `ui/tests/helpers.ts`. `storageFailingAt(n)` throws on its *n*-th call, as `throwingStorage` does (research R4, R11).
  Notes: Added `aRememberedListArb`, `aStoredEntriesArb` (entries tagged valid/invalid, IDs drawn from a shared pool of 1–5 so repeats occur, up to `MAX_REMEMBERED_LISTS * 2` entries with `size: 'max'`), `aStoredTextArb` (mixed array, non-array JSON, non-JSON text, or `null`), and `aRememberedListsArb` (for T020) to `ui/tests/arbitraries.ts`; `UUID` is now exported there so tests do not repeat it. `memoryStorage()` and `storageFailingAt(n, inner)` added to `ui/tests/helpers.ts`; `storageFailingAt` throws only on its n-th call. Deviation: `aStoredEntriesArb` is a tagged form of the stored array, so UP-8's expected result comes from the generator's tags, not from re-implementing `parse`.
- [x] T019 [US2] Write `ui/tests/your-lists.property.test.ts` with UP-7, UP-8 and UP-10, per [data-model.md](data-model.md#properties), passing `memoryStorage()` or `storageFailingAt(n)` to `loadYourLists` and `rememberList` (spec US2 #1, #2, #4; FR-006).
  Notes: `ui/tests/your-lists.property.test.ts`: `us2_01` (UP-7), `us2_02` (UP-8), `us2_04` (UP-10). Green on the current code. Red with PB-2 applied: `us2_01` failed, counterexample a stored array of two valid entries with the same ID `00000000-0000-1000-8000-000000000000`; `us2_02` failed on the same shape. Red-check of UP-10 (try/catch removed from `writable` for one run, then reverted): `us2_04` failed, counterexample `[null, {…}, 1970-01-01, 1]` (storage failing on its first call).
- [x] T020 [US2] Add UP-9 to `ui/tests/your-lists.property.test.ts`: `fc.commands` with `fc.modelRun`, commands `Remember(list)` and `Load`, against the model in [data-model.md](data-model.md#models) (remembered lists) (spec US2 #3, FR-006).
  Notes: `us2_03` (UP-9): `fc.commands` + `fc.modelRun`, commands `Remember(list)` (an already remembered list or a new one, any date) and `Load`, starting from `aRememberedListsArb`. First run crashed Vitest with a Node out-of-memory error: `fc.commands` with `size: 'max'` and no `maxCommands` generates unbounded sequences. Fixed with `maxCommands: MAX_REMEMBERED_LISTS * 2` (named `COMMANDS_MAX`). Green. Red-check (one run, reverted): `rememberList` appending instead of putting the list first → `us2_03` failed, counterexample `[[], Remember(…0000), Remember(…0001), Load]`. Deviation from data-model.md PB table: PB-2 is caught by UP-7 and UP-8, not by UP-9 (with PB-2 applied, `us2_03` passed), because `rememberList` itself never stores a repeated ID.
- [x] T021 [US2] Create planted bug PB-2, `ui/tests/planted/up7-keeps-repeated-list.patch`: `parse` in `ui/src/lib/your-lists.ts` drops the `seen.has(entry.id)` check. Header: `# UP-7 · your-lists.property.test.ts · 003 FR-006: parse keeps a repeated list`. `just test-ui-planted` reports it rejected (FR-014).
  Notes: PB-2 created with `git diff` after the edit, header prepended, file restored. `just test-ui-planted`: `up1-list-full-empty-message.patch: rejected (… us1_01 …)`, `up7-keeps-repeated-list.patch: rejected (… us2_01 …)`, wall 7.9 s. `property-tests.test.ts` (header check): 3 passed. US2 file: 4 tests, Vitest duration 2.3 s.

**Checkpoint**: US2 done

---

## Phase 5: User Story 3 - Late responses never show the wrong list or lose a task (Priority: P3)

**Goal**: The list page shows the last requested load and keeps every task once, in stored order,
with its last stored status, for every order of responses

**Independent Test**: `cd ui && npx vitest run tests/ListPage.scheduler.test.ts` passes;
`just test-ui-planted` reports PB-3 and PB-4 rejected

- [x] T022 [P] [US3] Add `aListArb` to `ui/tests/arbitraries.ts`: a valid `TaskList` with 0 to `MAX_TASKS` tasks at positions 1..n ([data-model.md](data-model.md#generators-uitestsarbitrariests)) (research R4).
  Notes: Added `aListArb` (valid `TaskList`: unique task IDs, `listId` = the list's ID, positions 1..n, title up to `LIST_TITLE_MAX_GRAPHEMES`; default array size keeps task counts small), plus `aLoadOutcomeArb` (ok with a list, 404 `list-not-found`, 400 `malformed-request`, 500–599, no response) for T023 and `aListActionsArb` for T024. The task-title generator is now exported as `aTaskTitleArb`.
- [x] T023 [US3] Write `ui/tests/ListPage.scheduler.test.ts` with UP-11, per [data-model.md](data-model.md#properties):
  - generate 2–4 list IDs, each with an outcome: ok, 404 `list-not-found`, 400 `malformed-request`, 500, or no response
  - wrap each stubbed reply in `s.schedule(...)` and navigate through `page.params.listId` with `flushSync`
  - finish with `await s.waitIdle(act)`, where `act` runs the step and then `flushSync()`
  - assert the page shows the outcome of the last ID

  Spec US3 #1–2, FR-007, research R7.
  Notes: `ui/tests/ListPage.scheduler.test.ts` `us3_01` (UP-11, covers US3 #1 and #2): 2–4 loads with unique IDs, each with an outcome and an `arrivesEarly` flag (release one reply before the next navigation). Two design facts found by running it: (1) a rejected promise built before the scheduler released it raised unhandled `TypeError: Failed to fetch` errors, so each reply is now built after release (`s.schedule(Promise.resolve(id)).then(() => responseFor(outcome))`); (2) `act` yields one macrotask (`setTimeout(0)`, as the existing `ListPage.test.ts` does) and then calls `flushSync()`, so the response-body reads settle; a yield, not a timed wait. Green, 0.6 s. Red with PB-3: failed after 6 runs, shrunk 77 times to two loads, `malformed-request` (opened first) and `500` (opened last), with the reply of the first released last: the page showed "List not found" instead of the failure notice.
- [x] T024 [US3] Add UP-12 to `ui/tests/ListPage.scheduler.test.ts`:
  - an in-memory fake server inside the test stores tasks and advances versions
  - it answers a stale version with `412 task-changed` plus `currentTask`, and appends added tasks
  - generate status clicks on tasks and task additions; deliver replies through the scheduler
  - assert each stored task shows once, ordered by `position`, with the last status the server sent to the page

  Spec US3 #3, FR-007, research R7.
  Notes: `us3_03` (UP-12) with an in-memory `FakeListServer` (stores status changes on the current version, else `412 task-changed` with `currentTask`; appends added tasks; numbers its own task IDs `ffffffff-ffff-ffff-bfff-…`). Actions: checkbox clicks, task additions (`fireEvent.input` + `fireEvent.submit`), another user's change on the server, and early replies. Oracle correction (first run): with only another user's change, the page kept the old status, which is correct (the page does not poll; 001 FR-018 shows the change on the page's next request for that task). The expected status is therefore the status the server last sent to the page (`sentStatus`), and the test is named `us3_03 … with the last status the page received`. Green, 1.6 s. Red with PB-4: failed (assertion plus Svelte `each_key_duplicate` errors), shrunk 54 times to one task and one click.
- [x] T025 [US3] Create planted bugs PB-3, `ui/tests/planted/up11-shows-stale-load.patch` (the list page drops `if (thisLoad !== latestLoad) return;`), and PB-4, `ui/tests/planted/up12-duplicates-changed-task.patch` (`replaceTask` appends instead of replacing). Both patch `ui/src/routes/lists/[listId]/+page.svelte`; headers per [data-model.md](data-model.md#planted-bugs-uitestsplanted). `just test-ui-planted` reports both rejected (FR-014).
  Notes: PB-3 and PB-4 created (`git diff`, header prepended, file restored). `just test-ui-planted`: PB-1, PB-2, PB-3, PB-4 all rejected, wall 11.7 s.

**Checkpoint**: US3 done

---

## Phase 6: User Story 4 - Forms and task status keep their rules for any sequence of actions (Priority: P4)

**Goal**: `TitleForm` and `TaskItem` match their models after every step of any generated
sequence

**Independent Test**: `cd ui && npx vitest run tests/TitleForm.model.test.ts tests/TaskItem.model.test.ts`
passes; `just test-ui-planted` reports PB-5 and PB-6 rejected

- [x] T026 [P] [US4] Add `aTitleTextArb` to `ui/tests/arbitraries.ts`: field text that includes blank text and the grapheme edge cases of `ui/tests/builders.ts` (research R4).
  Notes: Added `aTitleTextArb` (valid task titles, the blank title of `builders.ts`, each grapheme edge case of `builders.ts`, and any string). Also moved the inline data generators of T019–T024 into `ui/tests/arbitraries.ts` (Principle IX): `anInstantArb`, `aListLoadsArb`, and, for T027–T028, `aFormOutcomeArb` and `aTaskOutcomeArb`. The command generators (`fc.commands`) stay in the test files, because they build the test's command classes.
- [x] T027 [US4] Write `ui/tests/TitleForm.model.test.ts` with UP-13 (spec US4 #1–3, FR-008):
  - render `TitleForm` with a `send` stub that records `(title, key)` and returns promises the test settles
  - use `fc.commands` + `fc.asyncModelRun` with commands `Type(t)`, `Submit` and `Settle(saved | rejected | failed | lost)`
  - check the model in [data-model.md](data-model.md#models) after every step, using its fields `TitleForm.text`, `TitleForm.inFlight`, `TitleForm.failedText` and `TitleForm.lastKey`
  - change input values with `fireEvent` (research R8)
  Notes: `ui/tests/TitleForm.model.test.ts` `us4_01` (UP-13): `fc.commands` (max 20) + `fc.asyncModelRun`; commands `Type(t)`, `Submit`, `Settle(saved | rejected | failed | lost)`; checks after every step: field = `text`, button disabled exactly while a save is in flight, at most one open save, the key rule on each send, `onSuccess` once per saved reply. Deviation: `Submit` is also generated while a save is in flight (data-model.md enables it only when `inFlight` is null); it must then send nothing, which tests "at most one save in flight" directly. Green, 0.3 s. Red with PB-5: shrunk to `[Submit, Settle(rejected), Submit]` (second key differs). Extra red-check (one run, reverted): clearing the field on success whatever was typed → shrunk to `[Submit, Type("   "), Settle(saved)]`.
- [x] T028 [US4] Write `ui/tests/TaskItem.model.test.ts` with UP-14 (spec US4 #4–7, FR-008):
  - render `TaskItem` behind `stubFetch` with deferred replies, calling `rerender` on `onChanged`
  - use commands `Click`, `Retry` and `Settle(stored | not-found | changed + current | changed, no current | failed)`
  - check the model in [data-model.md](data-model.md#models) after every step, using its fields `TaskItem.stored`, `TaskItem.pending`, `TaskItem.retry` and `TaskItem.notice`

  If `rerender` cannot feed `onChanged` back: add a harness component under `ui/tests/` and note why (research R8).
  Notes: `ui/tests/TaskItem.model.test.ts` `us4_04` (UP-14): `rerender` on `onChanged` works (same pattern as `TaskItem.test.ts`); no harness component needed. `stubFetch` with deferred replies reads status, `If-Match` and `Idempotency-Key` from each request. Commands `Click`, `Retry`, `Settle(stored | not-found | changed + current | changed, no current | failed (503 or no response))`; checks after every step: checkbox = `stored.status`, rendered task version = `stored.version`, "try again" shown exactly when `retry` is set, notice text, at most one open request; key rule on each send. Deviations: (1) the model also clears `retry` and the notice when a change is sent, as `TaskItem.send` does (data-model.md does not say); (2) `Click` is also generated during a save and must send nothing. Green, 0.5 s. Red with PB-6: shrunk to `[task, Click, Settle(not-found)]` ("try again" shown). Extra red-check (one run, reverted): removing `event.preventDefault()` (optimistic checkbox) → shrunk to `[task, Click]`.
- [x] T029 [US4] Create planted bugs PB-5, `ui/tests/planted/up13-new-key-after-failure.patch` (`Submission.keyFor` in `ui/src/lib/submission.ts` returns a new key on every call), and PB-6, `ui/tests/planted/up14-retry-after-not-found.patch` (`TaskItem` in `ui/src/lib/components/TaskItem.svelte` offers a retry after `task-not-found`). Headers per [data-model.md](data-model.md#planted-bugs-uitestsplanted). `just test-ui-planted` reports both rejected (FR-014).
  Notes: PB-5 and PB-6 created (`git diff`, header prepended, file restored). `just test-ui-planted`: all 6 patches rejected (PB-1 `us1_01`, PB-2 `us2_01`, PB-3 `us3_01`, PB-4 `us3_03`, PB-5 `us4_01`, PB-6 `us4_04`), wall 16.5 s.

**Checkpoint**: US4 done. Every property has a planted bug: 6 patches, all rejected.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Time budgets, docs, the scenario map, and full validation

- [x] T030 Measure SC-004 on a clean checkout. Record the numbers in this task's notes:
  - `cd ui && npx vitest run` must take ≤ 19.2 s (Vitest duration)
  - `just test-ui-planted` must take ≤ 30 s (wall time)
  - If a limit is broken: lower the run count of the slowest property with a named constant and a comment citing the measurement (research R3, R10).
  Notes: Measured on the working tree (not a fresh clone; same files). `cd ui && npx vitest run`: 16 files, 116 tests, Vitest duration 7.92 s and 7.56 s (wall 9.7 s, 9.0 s); inside `just test` 6.99 s. Limit 19.2 s: met. `just test-ui-planted` with 6 patches: wall 16.5 s, 17.9 s (11.7 s with 4 patches). Limit 30 s: met. No run count lowered; every property keeps the default 100 runs.
- [x] T031 [P] Update `AGENTS.md` CI section:
  - Gates 2–3 also run `just test-ui-planted`, which re-checks `ui/tests/planted/*.patch` through `scripts/check-planted-bugs.sh` and `scripts/ui-planted-check.sh`.
  - If a property fails: replay it locally with the reported `seed` and `path` plus `endOnFailure: true`; never commit a replay.
  - If a code change stops a planted patch from applying: regenerate the patch.
  Notes: Three lines added to the `AGENTS.md` CI section, after the gate 10 line: gates 2–3 end with `just test-ui-planted`; replay with `seed`, `path` and `endOnFailure: true`, never commit a replay; regenerate a patch that stops applying.
- [x] T032 Run `just lint`: gate 1 passes, including ShellCheck on `scripts/ui-planted-check.sh`, Knip, Trivy and the repo checks (FR-013).
  Notes: First run failed: ESLint `no-magic-numbers` on `.at(-2)` in `ListPage.scheduler.test.ts` (replaced with a path regex). Then Knip: unused export `aTaskTitleArb` (made module-internal; `aLoadOutcomeArb` too). Final `just lint`: exit 0, wall 53.6 s; repo checks 11 files, 45 tests; Semgrep, ShellCheck, Trivy (vulnerabilities and licenses), Knip, `svelte-check` (0 errors, 0 warnings), gitleaks all pass. Knip still prints the hint "lefthook → Remove from ignoreDependencies"; `ui/knip.jsonc` is unchanged from HEAD and the hint does not fail the gate.
- [x] T033 Run `just test`: gates 2–3 pass, ending with `just test-ui-planted` reporting PB-1 to PB-6 rejected (SC-002).
  Notes: `just test`: exit 0, wall 173.4 s. Rust tests pass; line coverage 99.21% (domain), 98.75% (features), 95.15% (workspace); cargo mutants 85 mutants, 57 caught, 28 unviable, score 100%; UI 16 files, 116 tests, 6.99 s; `just test-ui-planted`: PB-1 to PB-6 all rejected.
- [x] T034 Run `cd ui && npx vitest run` twice and compare the reports: same tests, same results (SC-003, US1 #8).
  Notes: Two runs with `--reporter=json`, sorted list of file :: test :: status compared with `diff`: identical, 116 tests, 116 passed, 0 failed in both.
- [x] T035 Run `just build && just e2e`: the feature 001 end-to-end suite passes unchanged (SC-005).
  Notes: `just build` (wall 89.1 s) then `just e2e` (wall 28.7 s): exit 0, 37 passed, 9 skipped. The 9 skipped are `pseudo-locale.spec.ts`, skipped by design outside `just e2e-pseudo` (`test.skip(!isPseudoLocaleRun, …)`). No file under `ui/e2e/` changed.
- [x] T036 Add a "Scenario map" section to `specs/003-ui-property-tests/quickstart.md` mapping every acceptance scenario (US1 #1–13, US2 #1–4, US3 #1–3, US4 #1–7) to its test name and file (Principle III). Map US1 #2 to UP-2 (message) and to the 001 example tests "shows "saving failed" on a network failure and keeps the text" in `ui/tests/AddTaskForm.test.ts` and `ui/tests/CreateListForm.test.ts` (text kept, submit again). Map US2 #4 to UP-10 and the three 001 denied-storage tests named under UP-10 in data-model.md. Then run every step of `quickstart.md`.
  Notes: "Scenario map" added at the end of `quickstart.md`: 23 rows covering US1 #1–13, US2 #1–4, US3 #1–3, US4 #1–7, with US1 #2 → UP-2 plus the two 001 tests and US2 #4 → UP-10 plus the three 001 FR-029 tests. Quickstart steps run: 1 (T034), 2 (PB-1 applied, two runs print the same `seed: 20261206`, the same `path` and the same counterexample with slug `list-full`, then reverted), 3 (all US2–US4 files green), 4, 5 (T032, T033; `grep -r fast-check ui/src` finds nothing), 6 (T035). Step 4 finding: removing only the uniqueness assertion of UP-7 still gives `rejected`, because `us2_02` (UP-8) also catches PB-2; with both UP-7 uniqueness and the UP-8 assertion removed the runner prints `ACCEPTED — the check of UP-7 (your-lists.property.test.ts) no longer rejects this bug` and exits 1. Step 4's example text was not changed (only the Scenario map may be edited); open decision for the user. The new table is not Prettier-formatted; spec Markdown is outside the Prettier check (HEAD's `quickstart.md` also fails `prettier --check`).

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

## Phase 8: Convergence

- [X] T037 [US3] Extend UP-12 in `ui/tests/ListPage.scheduler.test.ts` so an older response can arrive after a newer one: let `FakeListServer` store a status change when the request arrives and release its response separately, and add a list reload action; assert each task shows the status of the newest version System returned, rename the test after US3 #3 ("…with the status of the newest version System returned"), and update its row in the `quickstart.md` Scenario map. Run it: it MUST fail against today's `replaceTask` (Red), per FR-007, US3/AC3 (partial)
  Notes: Red on today's code, seed 20261206: shrunk to add, reload, add (an add response after a reload shows the task twice: Svelte `each_key_duplicate`). With only the add fixed and no version check, it fails on run 14, shrunk to toggle, reload, toggle, then the older status response last (`[true, false]` vs `[false, false]`). Reload = leave the list and open it again.
- [X] T038 [US3] Make the list page keep the newest version of each task: in `replaceTask` (`ui/src/routes/lists/[listId]/+page.svelte`) ignore a task whose version is not higher than the one shown, so T037 passes (Green), per FR-007 (contradicts)
  Notes: Green. `replaceTask` became `showTask`, used for both status and add responses: a new task is appended, a known one replaced only by a higher version. PB-4 (`up12-duplicates-changed-task.patch`) no longer applied and was regenerated against `showTask`; `just test-ui-planted` rejects PB-1 to PB-6.
- [X] T039 [US3] Keep T037's shortest failing response order as an example test in `ui/tests/ListPage.test.ts` (an older status response arriving after a newer reload keeps the newer status), per FR-011, Edge Cases (missing)
  Notes: Two example tests, one per defect T037 found: `keeps the newer status when an older status response arrives after a reload` (fails without the version check) and `shows an added task once when its response arrives after a reload` (without the fix, Svelte throws `each_key_duplicate`; Vitest reports it as an unhandled error and the run exits 1, while the assertion itself still sees one row).
- [X] T040 [US3] Add another user's task additions to UP-12's generated actions (`FakeListServer`), and assert such a task shows only after the page's next request, per US3/AC3 (partial)
  Notes: `other-user-add` action and `FakeListServer.otherUserAdds`; the oracle checks only tasks sent to the page, so such a task shows only after a reload. UI suite: 118 tests pass in 7.8 s (SC-004 budget 19.2 s); lint, svelte-check, Knip clean.

## Phase 9: Convergence

- [X] T041 [US3] Add an "open another list" action to UP-12 in `ui/tests/ListPage.scheduler.test.ts` (a second list that loads), with status changes and additions still in flight; assert the page shows only tasks of the list opened last. Run it: it MUST fail against today's `showTask` (Red), per US3/AC1, FR-007 (contradicts)
  Notes: Red, seed 20261206, 105 shrinks: open list B, toggle its task, open list A (empty), B's response arrives → A shows B's task (`[ '!' ]` vs `[]`). UP-12 now runs on two generated lists (`aTwoListsArb`: different IDs, no shared task) behind `FakeApi`; the oracle checks only the list open at the end.
- [X] T042 [US3] Make the list page ignore a task System returns for a list other than the one shown: in `showTask` (`ui/src/routes/lists/[listId]/+page.svelte`), for both status and add responses, so T041 passes (Green), per US3/AC1, FR-007 (contradicts)
  Notes: Green. The page keeps `shownListId` (null while a load is pending); `showTask` adds a new task only if its `listId` matches. A known task skips the check (task IDs are UUIDs, OpenAPI `format: uuid`), so the 001 test `shows a changed task in the same position…`, whose tasks carry another `listId`, passes unchanged (SC-005). PB-3 and PB-4 no longer applied: both regenerated.
- [X] T043 [US3] Keep T041's shortest failing inputs as example tests in `ui/tests/ListPage.test.ts` (a late status response and a late add response of list A, after list B loaded, never show on list B), per FR-011 (missing)
  Notes: `it.each` over status change and addition: both fail without the `listId` check, pass with it.
- [X] T044 [US3] Make a failing UP-12 report its seed and shrunk counterexample: today, shrinking runs past the Vitest default timeout of 5 s and the report says only "Test timed out in 5000ms". Check with PB-4 that the report names both, per FR-010 (partial)
  Notes: Failing runs measured 7.6 s (no version check) and 12.8 s (no list check). UP-12 now uses `fc.interruptAfterTimeLimit(30 s, { failOnInterrupt: true })` (fast-check 4.11 plugin; it reports seed, path and the input shrunk so far) under a 35 s Vitest timeout. Checked: PB-4 and both bugs above report seed and counterexample with no timeout. A limit of 3 s, tried once, still reported seed, path and a counterexample shrunk 38 times.
- [X] T045 [US3] Make the example test `shows an added task once when its response arrives after a reload` fail through its own result when the page shows the task twice: today the test passes and only Svelte's unhandled `each_key_duplicate` error fails the run, per FR-011 (partial)
  Notes: The test records `uncaughtException` while it runs (removed in `onTestFinished`) and expects none. With the task appended twice it now fails on `expect(thrown).toEqual([])` with `each_key_duplicate`.
- [X] T046 [US3] Update research R7 in `research.md` to the clarified UP-12 (writes stored on arrival with only the response delayed, reloads, another user's additions, and the newest version System returned instead of "its last stored status"), per FR-007 (partial)
  Notes: R7 now names the two-list API, store-on-arrival, the generated actions, and the clarified oracle. The UP-12 row in `data-model.md` and the US3 #3 row in `quickstart.md` match. UI suite: 120 tests pass in 5.5 s and 7.1 s (SC-004 budget 19.2 s); `just test-ui-planted` rejects PB-1 to PB-6 in 15.4 s; lint, svelte-check, Knip clean (`aListArb` no longer exported).

## Phase 10: Convergence

- [X] T047 [US3] Let UP-12's `FakeListServer` build a load's response when the request arrives and release it through the scheduler like a write's, so a load answered before a write can reach the page after that write's response; update research R7 ("Loads answer at once") to match. Run it: it MUST fail against today's `load` (Red), per Edge Cases (a list reload races a status change), FR-007 (contradicts)
  Notes: Red against the page before T048 (commit 0193788): seed 20261206, failed after 121 runs, 150 shrinks, to toggle, reload, add (no-op): the reload's load arrives, then the status change arrives and is delivered, then the load is delivered → `[false]` vs `[true]`. Needed changes beyond the task text: (1) every request after the first load takes two scheduled steps, arrive then deliver, since a load answered before a write sent earlier needs a delayed arrival; (2) the first load answers at once (US3 #3 starts from "a list page with tasks"); (3) the oracle is now the latest-requested load plus write responses, newest version per task. Loads can now be built out of request order, and the old oracle counted dropped loads (US3 #2). (4) `UP12_NUM_RUNS = 200`: with 100 runs, seeds 1 to 8 found the race at runs 10 to 92, the fixed seed only at 121; recorded in R3 as an exception.
- [X] T048 [US3] Make a load keep a newer version System returned while the load was pending: in `load` (`ui/src/routes/lists/[listId]/+page.svelte`), a task in the load's response does not replace a newer version of it, so T047 passes (Green), per Edge Cases, FR-007 (contradicts)
  Notes: Green. While no list is shown, `showTask` keeps each returned task (newest version) in `returnedWhileLoading` (`SvelteMap`, per `svelte/prefer-svelte-reactivity`). When the latest load completes, `withNewer` replaces each loaded task by a newer returned version and adds new tasks of that list. 001 tests unchanged. PB-3 regenerated.
- [X] T049 [US3] Keep T047's shortest failing input as an example test in `ui/tests/ListPage.test.ts` (a status change, a reload whose response was built before the change was stored and arrives after the change's response: the page keeps the changed status), per FR-011 (missing)
  Notes: `keeps a changed status when a reload answered before the change arrives after it`: fails on the page before T048 (no "mark open" checkbox), passes with T048.

## Phase 11: Convergence

- [X] T050 [US3] Make UP-12 in `ui/tests/ListPage.scheduler.test.ts` fail on the fixed seed, within the default 100 runs, when `showTask` drops its version check (today it passes at 200 runs) and when `load` drops `withNewer`; then remove the UP-12 exception from research R3 and `UP12_NUM_RUNS`, per FR-007, plan: research R3 (partial)
  Notes: Runs to the first failure on the fixed seed, 100 runs, today's page passing (2.7 s): version check dropped from `showTask` → 20 (100 shrinks); `withNewer` dropped from `load` → 48 (191 shrinks, stopped by the 30 s limit, seed and input reported). Change: lists of at most 3 tasks (`LIST_TASKS_MAX`) and up to 24 actions at `size: 'max'`; fast-check's default size bounds arrays below `maxLength`, which is why `maxLength: 24` alone changed nothing. Rate across 30 seeds (fixed + 1–29) within 100 runs: version check 6/30, `withNewer` 23/30, so a fixed-seed catch of the version bug is closer to luck than to design. Other variants measured (fixed seed): original arbitraries −/121; ≤3 tasks 90/121; release weight ×2 −/59 on the real arbitraries. Checking FR-007 after every step (now done) changed no measured run count. Removed `UP12_NUM_RUNS` and the R3 exception.
- [X] T051 [US3] Add a planted bug `ui/tests/planted/up12-ignores-version.patch` (`showTask` replaces a known task without comparing versions) that UP-12 must reject, and add it to the data-model Planted bugs table, so a later weakening of UP-12 fails gates 2–3, per FR-014, Edge Cases (a later change weakens a generated-input test) (partial)
  Notes: PB-7 `up12-ignores-version.patch` added (header per contracts/ui-planted-bugs.md) with its data-model row; `just test-ui-planted` rejects PB-1 to PB-7.
- [X] T052 [US3] Re-measure the UI test run and `just test-ui-planted` on an idle machine and record both in the Notes: the T049 runs (11.6–21.6 s and 53 s) were taken at load average about 20, against budgets of 19.2 s and 30 s; if either is over on an idle machine, bring it under, per SC-004 (partial)
  Notes: Idle-machine measurement (1-minute load 1.8 to 3.1, raised by the runs themselves): `npm test` 6.62 s and 6.39 s (121 tests; budget 19.2 s); `just test-ui-planted` 15.2 s (budget 30 s). Before the fix, PB-7 made the check 50.0 s at load 0.9: a failing UP-12 shrank up to its 30 s limit. Fix: `scripts/ui-planted-check.sh` sets `UI_PLANTED_CHECK=1` and UP-12 then stops at its first failure without shrinking (`endOnFailure`); only UP-12 reads it, since `us1_09` checks the shrunk counterexample. Normal runs still shrink (FR-010).
