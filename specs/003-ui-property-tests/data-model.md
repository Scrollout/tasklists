# Data Model: UI Property-Based Tests

**Feature**: `003-ui-property-tests` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

No stored data changes. This feature adds test entities: properties, models, generators, and
planted bugs. It also changes how the UI reads four response fields (C-1 to C-4).

## Properties

Each property is one `fc.assert` with the fixed seed (research R2), named after its scenario
(Principle III), e.g. `it('us1_01 any failed save shows a catalog message', …)`.

| ID | Property (for every generated input) | Spec | Test file (`ui/tests/`) |
|----|--------------------------------------|------|-------------------------|
| UP-1 | Status 400–599 + any body → message is non-empty and in the catalog set for that input | US1 #1, FR-001 | `failure.property.test.ts` |
| UP-2 | Status 408 or 500–599 with no known problem type, or no response → the caller's "saving failed" message | US1 #2–3, FR-001 | `failure.property.test.ts` |
| UP-3 | "too long" with a `limit` that is missing or not a positive integer → the field's own limit | US1 #4, FR-002 | `failure.property.test.ts` |
| UP-4 | "rate limited" with a `retryAfterSeconds` that is missing or not a positive integer → wait 1 s | US1 #5, FR-003 | `failure.property.test.ts` |
| UP-5 | Same HTTP status and body, with the body's `status` changed to any value → same message | US1 #6, FR-004 | `failure.property.test.ts` |
| UP-6 | "task changed" with a `currentTask` that breaks the `Task` schema → `ApiResult` has no `currentTask` | US1 #7, FR-005 | `failure.property.test.ts` |
| UP-7 | Any stored text → `loadYourLists` returns `null`, or at most 50 entries, each valid, IDs unique; never throws | US2 #1, FR-006 | `your-lists.property.test.ts` |
| UP-8 | Stored array mixing valid and invalid entries → exactly the first 50 valid, first occurrence per ID, in stored order | US2 #2, FR-006 | `your-lists.property.test.ts` |
| UP-9 | Model: any sequence of `Remember(list)` and `Load` matches the remembered-lists model | US2 #3, FR-006 | `your-lists.property.test.ts` |
| UP-10 | Storage that throws on its *n*-th call, for any *n* → `loadYourLists` and `rememberList` never throw | US2 #4, FR-006 | `your-lists.property.test.ts` |
| UP-11 | List page: loads of 2–4 list IDs with any outcomes, replies in any order → page shows the outcome of the last load | US3 #1–2, FR-007 | `ListPage.scheduler.test.ts` |
| UP-12 | List page of two lists: status changes, additions (the page's and another user's), reloads, and opening the other list; every later request arrives and is answered in any order → only tasks of the list opened last; each task of the latest load or of a write response once, by `position`, with the status of its newest version | US3 #1, #3, FR-007 | `ListPage.scheduler.test.ts` |
| UP-13 | Model: any sequence on `TitleForm` matches the form model | US4 #1–3, FR-008 | `TitleForm.model.test.ts` |
| UP-14 | Model: any sequence on `TaskItem` matches the task-status model | US4 #4–7, FR-008 | `TaskItem.model.test.ts` |

**UP-10 and US2 #4**: the only storage callers are `rememberList` (in `CreateListForm` and the
list page) and `loadYourLists` (in `YourLists`). If neither function throws, creating lists,
adding tasks, and changing task status cannot be stopped by storage. The 001 example tests
"creates the list when the browser does not allow storage (FR-029)" (`CreateListForm.test.ts`),
"shows the list when the browser does not allow storage (FR-029)" (`ListPage.test.ts`), and "is
hidden when the browser does not allow storage (FR-029)" (`YourLists.test.ts`) cover the
components.

**Catalog set** (UP-1): the messages the catalog can produce for the input. It is built by
calling the `m.*` functions with:
- the field's limit, and the body's limit when it is a positive integer
- the body's wait when it is a positive integer, else 1
- `MAX_TASKS`

## Example tests and checks (not generated)

| Name | What it checks | Spec |
|------|----------------|------|
| `us1_04` … `us1_07` | One shortest failing input each for C-1 to C-4; written first, failing (Principle III) | US1 #4–7, #10, FR-011 |
| `us1_01` (kinds) | With the fixed seed, a sample of `aFailedResponseArb` holds every slug in `PROBLEM_SLUGS`, an unknown problem type, a body that is not a problem, and an empty body (`failure.property.test.ts`) | SC-001 |
| `us1_08` | `fc.readConfigureGlobal().seed` equals `PROPERTY_SEED` | US1 #8, FR-009 |
| `us1_09` | `fc.check` of a known-false property reports the seed and a shrunk counterexample; a second run with that seed reports the same one | US1 #9, FR-010 |
| `us1_11` | A test that calls `fetch` without a stub fails through the setup guard | US1 #11, FR-012 |
| `us1_12` | `fast-check` is a devDependency; no `ui/src` file imports it | US1 #12, FR-013, SC-005 |
| `us1_13` | The runner, with probe patches: a caught bug is reported rejected; an uncaught one ACCEPTED; a patch that no longer applies is named | US1 #13, FR-014 |

## Models

**Remembered lists** (UP-9)
- State: an array of `{ id, title }`, most recent first.
- `Remember(list)`: remove `list.id` from the array, put the list first, keep the first 50.
- `Load`: the real `loadYourLists` returns the model's IDs and titles in order.

**`TitleForm`** (UP-13)
- State:
  - `text`: field value
  - `inFlight`: the text being sent, or null
  - `failedText`: the last text that failed, or null
  - `lastKey`: the key sent last
- Commands:
  - `Type(t)`: `text = t`
  - `Submit`: generated at any time. While `inFlight` is set it must send nothing (the button
    is disabled). Otherwise the key is the same as `lastKey` if `failedText === text`, else
    new; then `inFlight = text`.
  - `Settle(saved)`: `failedText = null`. If the field still holds the sent text, it is cleared;
    otherwise the typed text stays.
  - `Settle(rejected | failed | lost)`: `failedText = inFlight`.
- Checks after every step:
  - at most one save in flight
  - the field shows `text`
  - the key rule above (001 FR-015)

**`TaskItem`** (UP-14)
- State:
  - `stored`: status and version as last confirmed
  - `pending`: the change sent, or null
  - `retry`: the change offered for retry, or null
  - `notice`: none, saving failed, changed by another user, or reload
- Commands:
  - `Click`: generated at any time. While `pending` is set it must send nothing. Otherwise it
    sends `{ opposite of stored status, stored version }`
  - `Retry`: only if `retry` is set and `pending` is null; resends the same change with the same
    key
  - Every send clears `retry` and `notice`, as `TaskItem.send` does
  - `Settle(stored)`: stores the change, `retry = null`
  - `Settle(changed + current)`: `stored` becomes the current task, notice = changed by another
    user
  - `Settle(changed, no current)` and `Settle(not-found)`: `retry = null`, notice = reload
  - `Settle(failed)`: `retry = pending`, notice = saving failed
- Checks after every step:
  - the checkbox shows `stored.status`, never an unconfirmed one
  - "try again" is visible exactly when `retry` is set

## Generators (`ui/tests/arbitraries.ts`)

| Generator | Produces | Source of shape and bounds |
|-----------|----------|----------------------------|
| `aTaskArb` | valid `Task` | `api.d.ts` `Task`; `TASK_TITLE_MAX_GRAPHEMES`, `MAX_TASKS` |
| `anInvalidTaskArb` | a `Task` with one field broken (missing, wrong type, out of bounds) | same |
| `aListArb` | valid `TaskList` with 0–`MAX_TASKS` tasks, positions 1..n | `api.d.ts` `TaskList` |
| `aProblemBodyArb` | a valid problem body for any slug in `PROBLEM_SLUGS`, with that slug's fields | `problems.ts`, `api.d.ts` |
| `aFailedResponseArb` | status 400–599, plus a body that is one of: a valid problem, a problem with broken fields, any JSON (`fc.jsonValue`), text, or empty | above |
| `aRememberedListArb` / `aStoredTextArb` | a valid entry; any stored text (valid array, mixed array, non-array JSON, non-JSON) | `your-lists.ts` |
| `aTitleTextArb` | field text, including blank and grapheme edge cases | `builders.ts` edge cases |

Constants: `PROPERTY_SEED` (R2), plus a run count only where R3 requires one.

## Planted bugs (`ui/tests/planted/`)

One planted bug for each property test file (FR-014); at least 4 are required in total (SC-002).

| ID | Patch | Bug | Caught by |
|----|-------|-----|-----------|
| PB-1 | `up1-list-full-empty-message.patch` | `writeFailureMessage` returns `''` for `list-full` | UP-1 |
| PB-2 | `up7-keeps-repeated-list.patch` | `parse` drops the `seen.has(entry.id)` check | UP-7, UP-8 (UP-9 cannot: `rememberList` never stores a repeated ID) |
| PB-3 | `up11-shows-stale-load.patch` | the list page drops `if (thisLoad !== latestLoad) return;` | UP-11 |
| PB-4 | `up12-duplicates-changed-task.patch` | `showTask` appends the changed task instead of replacing it | UP-12 |
| PB-5 | `up13-new-key-after-failure.patch` | `Submission.keyFor` returns a new key on every call | UP-13 |
| PB-6 | `up14-retry-after-not-found.patch` | `TaskItem` offers a retry after `task-not-found` | UP-14 |
| PB-7 | `up12-ignores-version.patch` | `showTask` replaces a known task without comparing versions | UP-12 |

Header format: [contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md).

## Product changes (C-1 to C-4)

| ID | File | Change | Spec |
|----|------|--------|------|
| C-1 | `ui/src/lib/failure.ts` | Uses `error.limit` only if it is a positive integer; else the field's `titleMax` | FR-002 |
| C-2 | `ui/src/lib/failure.ts` | Uses `retryAfterSeconds` only if it is a positive integer; else `FALLBACK_WAIT_SECONDS` | FR-003 |
| C-3 | `ui/src/lib/api/client.ts` | `toProblem` takes `status` from `response.status` only | FR-004 |
| C-4 | `ui/src/lib/api/client.ts` | `toProblem` keeps `currentTask` only if it matches the `Task` schema (research R6); `TaskItem` is unchanged | FR-005 |
