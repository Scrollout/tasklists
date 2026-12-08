# Research: UI Property-Based Tests

**Feature**: `003-ui-property-tests` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

Sources checked on 2026-12-06: the npm registry (`npm view`), the published `fast-check` 4.11.0
type declarations (`lib/fast-check.d.ts`), the `@fast-check/vitest` 0.6.1 README, the repository
code under `ui/`, `scripts/check-planted-bugs.sh`, `openapi/openapi.yaml`, and a local UI test run.

## R1 · Dependency: `fast-check` only

- **Decision**: add `fast-check` `^4.11.0` to `ui/package.json` `devDependencies`. Call
  `fc.assert` inside Vitest `it` blocks. Do not add `@fast-check/vitest`.
- **Rationale**: `fast-check` 4.11.0 is MIT and depends only on `pure-rand` `^8.0.0` (MIT).
  Both are on the `trivy.yaml` license list. `fc.assert` throws on failure with the seed, the
  path, and the shrunk counterexample in its message, so Vitest shows them without a plugin.
  Vitest 4.1.12 is already installed.
- **Alternatives considered**: `@fast-check/vitest` 0.6.1 (MIT; adds `test.prop`). Rejected: one
  more dependency, and no capability the spec needs; `fc.assert` is enough.

## R2 · Fixed seed and replay

- **Decision**: `ui/tests/setup.ts` calls `fc.configureGlobal({ seed: PROPERTY_SEED })` once.
  `PROPERTY_SEED` is a named constant in `ui/tests/arbitraries.ts`. To replay a failure, pass the
  reported `seed` and `path` to that one `fc.assert` call locally, with `endOnFailure: true`.
  Never commit a replay.
- **Rationale**: `fast-check` reads `seed` from its global parameters ("It can be forced to replay
  a failed run"). `endOnFailure` "replays only the minimal counterexample" when given with `seed`
  and `path` (`Parameters` docs). One fixed seed meets constitution Principle III (fixed seed,
  deterministic tests) and FR-009.
- **Alternatives considered**: a seed taken from an environment variable. Rejected: it adds a
  config path that CI never uses, and Principle III forbids changing seeds between runs.

## R3 · Runs per property

- **Decision**: keep the default of 100 runs per property (`numRuns`). Lower it only for one
  property whose measured time breaks SC-004. Record the measurement next to the named constant.
- **Rationale**: the default is "100 by default" (`Parameters.numRuns`). Baseline measured on
  2026-12-06: `npx vitest run` → 10 files, 93 tests, 4.23 s (Vitest duration), 5.8 s wall time.
  SC-004 allows +15 s.
- **Alternatives considered**: fixing a lower count for all properties up front. Rejected: no
  measurement supports it.

## R4 · Shared generators (Principle IX)

- **Decision**: one module, `ui/tests/arbitraries.ts`, holds every generator. Valid API data
  follows `ui/src/lib/generated/api.d.ts` and the limits in `ui/src/lib/generated/limits.ts`.
  Problem types come from `PROBLEM_SLUGS` in `ui/src/lib/generated/problems.ts`. Invalid data is
  built in the same module, from `fc.jsonValue()`, `fc.string()`, and field-level invalid values,
  and is used only where a story tests it.
- **Rationale**: Principle IX: "Test data MUST come from test-data builders, `proptest`
  generators, and `fast-check` arbitraries, not literals". The existing builders stay in
  `ui/tests/builders.ts`.
- **Alternatives considered**: generators per test file. Rejected: the same API types would be
  defined several times and drift.

## R5 · Where failed-save properties run (US1)

- **Decision**: drive the real client code: `stubFetch` (existing helper) returns a generated
  `Response`. The test calls the exported request function (e.g. `addTask`), then passes the
  `ApiResult` to `writeFailureMessage`. No response → `stubFetchNetworkFailure`.
- **Oracle**: the test builds the set of messages the catalog can produce for that input. It
  calls each `m.*` message function with the field's limit, the valid limit from the body, the
  wait, and `MAX_TASKS`. The message must be in that set and non-empty. Status 408, status
  500–599, and no response must give the "saving failed" message of the caller.
- **Rationale**: this exercises `toProblem`, where the four unchecked fields are read
  (`ui/src/lib/api/client.ts`). It does not repeat the mapping logic in the test.
- **Alternatives considered**: calling `writeFailureMessage` with generated `ProblemInfo`
  objects. Rejected: it skips `toProblem`, which is where FR-002 to FR-005 apply.

## R6 · Product changes for responses outside the contract (FR-002 to FR-005)

- **Decision**:
  - FR-004 → `toProblem` sets `status` from `response.status` only.
  - FR-005 → `toProblem` keeps `currentTask` only if it matches the `Task` schema in
    `openapi/openapi.yaml`:
    - `id` and `listId` are UUID strings
    - `title` is a non-empty string
    - `position` is an integer from 1 to `MAX_TASKS`
    - `status` is `open` or `done`
    - `version` is an integer ≥ 1
    Otherwise `currentTask` is `undefined`. `TaskItem` already treats that case as final: no
    retry, and the reload message (`m.task_changed_reload`).
  - FR-002 → `writeFailureMessage` uses `error.limit` only if it is a positive integer.
  - FR-003 → `writeFailureMessage` uses `retryAfterSeconds` only if it is a positive integer;
    otherwise `FALLBACK_WAIT_SECONDS` (1).
- **Rationale**: RFC 9457 §3.1.3 makes the body's `status` advisory (spec clarification). The
  OpenAPI document states `limit: integer`, `retryAfterSeconds: integer, minimum: 1`, and the
  `Task` bounds above. The version maximum (2147483647) is not checked: it is not among the
  generated limits (Principle IX), and the server rejects a stale or invalid `If-Match` with a
  problem that FR-001 already covers.
- **Test-first** (Principle III): each change starts with a failing example test named after
  its scenario (`us1_04` to `us1_07`). Each example uses the shortest failing input the property
  finds (FR-011).

## R7 · Out-of-order responses (US3)

- **Decision**: `fc.scheduler()` wraps each stubbed `fetch` reply in `s.schedule(...)`. The test
  drives navigation through the existing reactive `page` stand-in (`ui/tests/pageState.svelte.ts`)
  and `flushSync`. It ends with `await s.waitIdle(act)`, where `act` runs the step and then
  `flushSync()`.
- **Fake server for US3 #3**: an in-memory API of two lists inside the test. It stores tasks,
  advances versions, answers `412 task-changed` with `currentTask` on a stale version, and
  appends added tasks. The first load answers at once (US3 #3 starts from a loaded page). Every
  later request takes two scheduled steps: it arrives (a load reads the tasks as stored then; a
  write is stored then), then its response is delivered. So a load answered before a write can
  reach the page after that write's response (Edge Cases: a list reload races a status change).
- **Generated actions**: status clicks, task additions, another user's changes and additions,
  reloads (leave the list and open it again), opening the other list, and releasing one
  response.
- **Expected result** (clarified 2026-12-07, FR-007): the page shows only tasks of the list
  opened last: each task of the latest load or of a write response shows once, ordered by
  `position`, with the status of its newest version. A load the page requested earlier is
  dropped (US3 #2), so its tasks do not count. A task another user adds or changes shows only
  after the page's next request.
- **Rationale**: per the `Scheduler` docs, `waitIdle` "comes with a more predictable behavior
  awaiting all scheduled and reachable tasks to be completed", and `customAct` wraps each step.
  The existing test "drops a slow response of the list the user already left" tries one order
  with a hand-made gate; the scheduler tries many.
- **Alternatives considered**: `fc.scheduledModelRun`. Rejected for US3: the actions are few, and
  the property is about the final state.

## R8 · Model-based tests (US2 #3, US4)

- **Decision**: use `fc.commands` with `fc.asyncModelRun`, or `fc.modelRun` for the synchronous
  remembered-lists functions. Each command has `check(model)` and `run(model, real)`.
  - **`TitleForm`**: rendered directly, with a `send` stub that returns promises the test settles.
    Commands: `Type(text)`, `Submit`, `Settle(outcome)` with outcome ∈ {saved, rejected, failed,
    lost}.
  - **`TaskItem`**: rendered with `rerender` on `onChanged`, behind `stubFetch` with deferred
    replies. Commands: `Click`, `Retry`, `Settle(outcome)` with outcome ∈ {stored, not-found,
    changed + current task, changed without current task, failed}.
  - Model-based tests change input values with `fireEvent` (Testing Library), not `userEvent`.
- **Rationale**: `fc.commands` + `asyncModelRun` are the documented model-based API
  (`fast-check.d.ts`: `commands`, `asyncModelRun`, `scheduledModelRun`). `userEvent` types one key
  at a time, which costs time over 100 runs and is not what these rules depend on. The existing
  example tests keep `userEvent`.
- **Alternatives considered**: a harness `.svelte` component for `TaskItem`. Rejected unless
  `rerender` proves insufficient: one file fewer.

## R9 · Planted bugs for UI tests (FR-014)

- **Decision**:
  - **Runner**: reuse `scripts/check-planted-bugs.sh` through its `PROOF_CMD` hook. It applies
    each patch in a temporary worktree and runs the command once per patch: exit 0 = bug
    accepted (fail), 1 = rejected, other = could not run.
  - **Patches**: live in `ui/tests/planted/*.patch`.
  - **Command**: the new `scripts/ui-planted-check.sh <test file>`. It copies the main
    `ui/node_modules` into the worktree (see Fallback), and the gitignored generated folders
    (`ui/src/lib/generated`, `ui/src/lib/paraglide`), and runs `npx vitest run` on that one file
    with the JSON reporter. Exit codes:
    - 1 if at least one test failed (an assertion, or an error thrown inside a test)
    - 0 if all tests passed
    - 2 if no test ran or a file failed to load
  - **Message wording**: the runner's two messages "the proof of …" and "the proof check did not
    run" become "the check of …" and "the check did not run". The existing
    `planted-runner.test.ts` patterns (`ACCEPTED.*PR-9.*Probe::rule`) still match.
- **Rationale**:
  - One runner for every planted bug (Principle IX); `PROOF_CMD` already exists for exactly this
    kind of test hook.
  - Patches stay outside `proofs/`: that folder triggers gate 10 through the `proofs` path filter
    (`.github/ci-paths.yml`).
  - `ui/**` falls under the `code` filter, so gates 2–3 run when a patch or its target changes.
- **Fallback (taken)**: the first design linked `node_modules` into the worktree. T006 showed it
  fails: Vitest could not load `/@fs/…/@testing-library/svelte/src/vitest.js` through the link.
  The script copies `ui/node_modules` with `cp -a --reflink=auto` instead (about 4.3 s for
  488 MB per worktree). Running Vitest from the main worktree with `--root` was not needed.
- **Patch header**: `# <property id> · <test file> · 003 <FR>: <bug>`. The second field names
  the test file the runner passes to the command.
- **Alternatives considered**:
  - Stryker mutation testing: rejected in clarification (option C).
  - A second runner script: rejected as duplicate logic.

## R10 · Where the planted re-check runs and what it costs

- **Decision**: a new `just test-ui-planted` recipe runs the runner with
  `PLANTED_DIR=ui/tests/planted PROOF_CMD=scripts/ui-planted-check.sh`. `just test` (gates 2–3)
  calls it after `npm test`.
- **Cost estimate**: one Vitest run of one file per patch, in parallel jobs (`PLANTED_JOBS`
  defaults to the number of CPUs; standard GitHub-hosted Linux runners for private repositories
  have 2). With 6 patches (data-model.md) that is 3 rounds of one file each. SC-004 caps the
  re-check at 30 s. Measure in implementation; if over: find the slowest patch and lower the
  runs of its property (R3).

## R11 · Guards: no network, no shipped bytes

- **Decision**:
  - **No network** (FR-012, US1 #11): `ui/tests/setup.ts` installs a default `fetch` stub before
    each test. It records any call that no test stub replaced; `afterEach` fails the test if it
    recorded one. The guard is needed because `call` turns any thrown error into
    `{ kind: 'network' }`, so a bare throwing stub would pass silently. Property tests of stored
    lists pass an in-memory `Storage` to `loadYourLists` and `rememberList`, which already accept
    one.
  - **Zero shipped bytes** (SC-005): a repo check (`ui/tests/repo/property-tests.test.ts`)
    asserts:
    - `fast-check` is in `devDependencies`, not `dependencies`
    - no file under `ui/src/` imports it
    - every `ui/tests/planted/*.patch` has a valid header and names an existing test file
- **Rationale**: `vite build` bundles only what `ui/src` imports. A test that checks imports is
  cheaper than a build in gate 1.
