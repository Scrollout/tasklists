// Generators for generated-input tests (constitution Principle IX; spec 003, research R4).
// Shapes and bounds come from the generated API types, limits, and problem types; never literals.
import fc from 'fast-check';
import type { components } from '../src/lib/generated/api';
import {
  LIST_TITLE_MAX_GRAPHEMES,
  MAX_TASKS,
  TASK_TITLE_MAX_GRAPHEMES,
} from '../src/lib/generated/limits';
import { PROBLEM_SLUGS, PROBLEM_TYPE_BASE } from '../src/lib/generated/problems';
import { HTTP_STATUS } from '../src/lib/problems';
import { MAX_REMEMBERED_LISTS, type RememberedList } from '../src/lib/your-lists';
import { aBlankTitle, graphemeEdgeCases } from './builders';

/** The one seed of every generated-input run (constitution Principle III; research R2). */
export const PROPERTY_SEED = 20_261_206;

/** Lowest and highest HTTP status of a failed save (spec 003 FR-001). */
const FIRST_ERROR_STATUS = HTTP_STATUS.badRequest;
export const LAST_ERROR_STATUS = 599;

type Task = components['schemas']['Task'];
type TaskStatus = Task['status'];
const TASK_STATUSES: readonly TaskStatus[] = ['open', 'done'];
const FIELD_ERROR_CODES = ['required', 'too-long', 'invalid-character'] as const;

/** A task title the API accepts: 1 to the limit of graphemes, not blank after trimming. */
const aTaskTitleArb = fc
  .string({ unit: 'grapheme', minLength: 1, maxLength: TASK_TITLE_MAX_GRAPHEMES })
  .filter((title) => title.trim().length > 0);

/** A positive integer, as the API sends for limits, waits, and versions. */
const aPositiveIntegerArb = fc.integer({ min: 1 });

/** A valid `Task` (`openapi/openapi.yaml`; research R6). */
export const aTaskArb: fc.Arbitrary<Task> = fc.record({
  id: fc.uuid(),
  listId: fc.uuid(),
  title: aTaskTitleArb,
  position: fc.integer({ min: 1, max: MAX_TASKS }),
  status: fc.constantFrom(...TASK_STATUSES),
  version: aPositiveIntegerArb,
});

/** A value that is not a positive integer: zero, negative, fractional, text, or null. */
const aNotPositiveIntegerArb: fc.Arbitrary<unknown> = fc.oneof(
  fc.constant(0),
  fc.integer({ max: -1 }),
  fc.double({ noNaN: true, noDefaultInfinity: true }).filter((value) => !Number.isInteger(value)),
  fc.string(),
  fc.constant(null),
);

/** UUID text, the shape of `Task.id` and `Task.listId` (research R6). */
export const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

const TASK_FIELDS = ['id', 'listId', 'title', 'position', 'status', 'version'] as const;
type TaskField = (typeof TASK_FIELDS)[number];

/** A value that breaks one `Task` field's schema. */
const brokenFieldValue: Record<TaskField, fc.Arbitrary<unknown>> = {
  id: fc.oneof(
    fc.string().filter((text) => !UUID.test(text)),
    fc.integer(),
  ),
  listId: fc.oneof(
    fc.string().filter((text) => !UUID.test(text)),
    fc.integer(),
  ),
  title: fc.oneof(fc.constant(''), fc.integer(), fc.constant(null)),
  position: fc.oneof(fc.constant(0), fc.constant(MAX_TASKS + 1), aNotPositiveIntegerArb),
  status: fc.oneof(
    fc.string().filter((text) => !(TASK_STATUSES as readonly string[]).includes(text)),
    fc.integer(),
  ),
  version: aNotPositiveIntegerArb,
};

/** A `currentTask` value that breaks the `Task` schema: one field missing or invalid, or not an object. */
const anInvalidTaskArb: fc.Arbitrary<unknown> = fc.oneof(
  fc
    .tuple(aTaskArb, fc.constantFrom(...TASK_FIELDS))
    .map(([task, field]) =>
      Object.fromEntries(Object.entries(task).filter(([key]) => key !== field)),
    ),
  fc
    .tuple(aTaskArb, fc.constantFrom(...TASK_FIELDS))
    .chain(([task, field]) =>
      brokenFieldValue[field].map((value) => ({ ...task, [field]: value })),
    ),
  fc.array(fc.jsonValue()),
);

type ProblemSlug = (typeof PROBLEM_SLUGS)[number];

/** Fields each problem type adds to the base problem (`api.d.ts`). */
function slugFields(slug: ProblemSlug): fc.Arbitrary<Record<string, unknown>> {
  switch (slug) {
    case 'validation-failed':
      return fc
        .array(
          fc.record(
            {
              field: fc.string(),
              code: fc.constantFrom(...FIELD_ERROR_CODES),
              limit: aPositiveIntegerArb,
            },
            { requiredKeys: ['field', 'code'] },
          ),
          { minLength: 1 },
        )
        .map((errors) => ({ errors }));
    case 'rate-limited':
      return aPositiveIntegerArb.map((retryAfterSeconds) => ({ retryAfterSeconds }));
    case 'task-changed':
      return aTaskArb.map((currentTask) => ({ currentTask }));
    default:
      return fc.constant({});
  }
}

/** A valid problem body for any problem type in `PROBLEM_SLUGS`, with that type's fields. */
export const aProblemBodyArb: fc.Arbitrary<Record<string, unknown>> = fc
  .constantFrom(...PROBLEM_SLUGS)
  .chain((slug) =>
    fc
      .tuple(
        fc.string(),
        fc.integer({ min: FIRST_ERROR_STATUS, max: LAST_ERROR_STATUS }),
        slugFields(slug),
      )
      .map(([title, status, fields]) => ({
        type: `${PROBLEM_TYPE_BASE}${slug}`,
        title,
        status,
        ...fields,
      })),
  );

/** FR-002: a "too long" error whose limit is missing or not a positive integer. */
export const aTooLongWithoutValidLimitArb: fc.Arbitrary<Record<string, unknown>> = fc
  .tuple(fc.option(aNotPositiveIntegerArb, { nil: undefined }), fc.string())
  .map(([limit, title]) => ({
    type: `${PROBLEM_TYPE_BASE}validation-failed`,
    title,
    errors: [
      limit === undefined
        ? { field: title, code: 'too-long' }
        : { field: title, code: 'too-long', limit },
    ],
  }));

/** FR-003: a "rate limited" problem whose wait is missing or not a positive integer. */
export const aRateLimitedWithoutValidWaitArb: fc.Arbitrary<Record<string, unknown>> = fc
  .tuple(fc.option(aNotPositiveIntegerArb, { nil: undefined }), fc.string())
  .map(([retryAfterSeconds, title]) =>
    retryAfterSeconds === undefined
      ? { type: `${PROBLEM_TYPE_BASE}rate-limited`, title }
      : { type: `${PROBLEM_TYPE_BASE}rate-limited`, title, retryAfterSeconds },
  );

/** FR-004: any value a body may state as its status. */
export const aBodyStatusArb: fc.Arbitrary<unknown> = fc.oneof(
  fc.integer(),
  fc.string(),
  fc.constant(null),
);

/** FR-005: a "task changed" problem whose current task breaks the `Task` schema. */
export const aTaskChangedWithInvalidTaskArb: fc.Arbitrary<Record<string, unknown>> = fc
  .tuple(anInvalidTaskArb, fc.string())
  .map(([currentTask, title]) => ({
    type: `${PROBLEM_TYPE_BASE}task-changed`,
    title,
    currentTask,
  }));

/** A problem body with one field outside the contract (spec 003 FR-002 to FR-005). */
const aBrokenProblemBodyArb: fc.Arbitrary<Record<string, unknown>> = fc.oneof(
  aTooLongWithoutValidLimitArb,
  aRateLimitedWithoutValidWaitArb,
  fc.tuple(aProblemBodyArb, aBodyStatusArb).map(([body, status]) => ({ ...body, status })),
  aTaskChangedWithInvalidTaskArb,
  // A "task changed" problem without its current task.
  fc.string().map((title) => ({ type: `${PROBLEM_TYPE_BASE}task-changed`, title })),
  // Errors that are not a list of field errors.
  fc
    .tuple(fc.jsonValue(), fc.string())
    .map(([errors, title]) => ({ type: `${PROBLEM_TYPE_BASE}validation-failed`, title, errors })),
  // A problem type the client does not know.
  fc
    .tuple(fc.string(), fc.string())
    .filter(([slug]) => !(PROBLEM_SLUGS as readonly string[]).includes(slug))
    .map(([slug, title]) => ({ type: `${PROBLEM_TYPE_BASE}${slug}`, title })),
  fc.string().map((title) => ({ type: 'about:blank', title })),
);

/** What a failed save gets back; `responseOf` turns it into a fresh `Response`. */
export type FailedResponse =
  | { kind: 'problem' | 'broken-problem'; status: number; body: Record<string, unknown> }
  | { kind: 'json'; status: number; body: fc.JsonValue }
  | { kind: 'text'; status: number; body: string }
  | { kind: 'empty'; status: number };

/** Any status of a failed save. */
export const anErrorStatusArb = fc.integer({ min: FIRST_ERROR_STATUS, max: LAST_ERROR_STATUS });

/** Status 400–599 with a valid problem, a problem with broken fields, any JSON, text, or nothing. */
export const aFailedResponseArb: fc.Arbitrary<FailedResponse> = fc.oneof(
  fc
    .tuple(anErrorStatusArb, aProblemBodyArb)
    .map(([status, body]) => ({ kind: 'problem' as const, status, body })),
  fc
    .tuple(anErrorStatusArb, aBrokenProblemBodyArb)
    .map(([status, body]) => ({ kind: 'broken-problem' as const, status, body })),
  fc
    .tuple(anErrorStatusArb, fc.jsonValue())
    .map(([status, body]) => ({ kind: 'json' as const, status, body })),
  fc
    .tuple(anErrorStatusArb, fc.string())
    .map(([status, body]) => ({ kind: 'text' as const, status, body })),
  anErrorStatusArb.map((status) => ({ kind: 'empty' as const, status })),
);

/** A fresh `Response` for a generated failed response (a body can be read once). */
export function responseOf(failed: FailedResponse): Response {
  switch (failed.kind) {
    case 'problem':
    case 'broken-problem':
      return new Response(JSON.stringify(failed.body), {
        status: failed.status,
        headers: { 'Content-Type': 'application/problem+json' },
      });
    case 'json':
      return new Response(JSON.stringify(failed.body), {
        status: failed.status,
        headers: { 'Content-Type': 'application/json' },
      });
    case 'text':
      return new Response(failed.body, {
        status: failed.status,
        headers: { 'Content-Type': 'text/html' },
      });
    case 'empty':
      return new Response(null, { status: failed.status });
  }
}

// --- Remembered lists (spec 003 US2; `ui/src/lib/your-lists.ts`) ---

/** Stored entries go up to this many times the limit, so arrays longer than the limit occur. */
export const LIMIT_OVERSHOOT_FACTOR = 2;
const STORED_ENTRIES_MAX = MAX_REMEMBERED_LISTS * LIMIT_OVERSHOOT_FACTOR;
/** IDs shared across one stored array, so repeated lists occur. */
const SHARED_IDS_MAX = 5;

/** Any valid instant, e.g. when a list was last used. */
export const anInstantArb: fc.Arbitrary<Date> = fc.date({ noInvalidDate: true });

/** An instant as `your-lists.ts` stores it: ISO 8601 text that `Date.parse` reads. */
const aLastUsedAtArb = anInstantArb.map((date) => date.toISOString());

/** A list title as stored: any non-empty text (titles come from the API). */
const aStoredTitleArb = fc.string({ minLength: 1 });

/** A valid remembered list, with its ID drawn from `idArb`. */
function rememberedListWith(idArb: fc.Arbitrary<string>): fc.Arbitrary<RememberedList> {
  return fc.record({ id: idArb, title: aStoredTitleArb, lastUsedAt: aLastUsedAtArb });
}

/** A valid remembered list (`RememberedList`). */
export const aRememberedListArb: fc.Arbitrary<RememberedList> = rememberedListWith(fc.uuid());

/** A stored entry that is not a valid remembered list: one field missing or broken, or no object. */
function invalidEntryWith(idArb: fc.Arbitrary<string>): fc.Arbitrary<unknown> {
  const valid = rememberedListWith(idArb);
  const fields = ['id', 'title', 'lastUsedAt'] as const;
  return fc.oneof(
    fc
      .tuple(valid, fc.constantFrom(...fields))
      .map(([entry, field]) =>
        Object.fromEntries(Object.entries(entry).filter(([key]) => key !== field)),
      ),
    fc
      .tuple(
        valid,
        fc.string().filter((text) => !UUID.test(text)),
      )
      .map(([entry, id]) => ({ ...entry, id })),
    valid.map((entry) => ({ ...entry, title: '' })),
    fc
      .tuple(
        valid,
        fc.string().filter((text) => Number.isNaN(Date.parse(text))),
      )
      .map(([entry, lastUsedAt]) => ({ ...entry, lastUsedAt })),
    fc.oneof(fc.integer(), fc.string(), fc.constant(null), fc.array(fc.jsonValue())),
  );
}

/** One stored entry, tagged with whether `your-lists.ts` must accept it. */
export interface StoredEntry {
  entry: unknown;
  valid: boolean;
}

/** A stored array mixing valid and invalid entries; IDs repeat, and it can exceed the limit. */
export const aStoredEntriesArb: fc.Arbitrary<StoredEntry[]> = fc
  .array(fc.uuid(), { minLength: 1, maxLength: SHARED_IDS_MAX })
  .chain((shared) => {
    const idArb = fc.oneof(fc.constantFrom(...shared), fc.uuid());
    return fc.array(
      fc.oneof(
        rememberedListWith(idArb).map((entry) => ({ entry, valid: true })),
        invalidEntryWith(idArb).map((entry) => ({ entry, valid: false })),
      ),
      { maxLength: STORED_ENTRIES_MAX, size: 'max' },
    );
  });

/** Any stored text: a valid or mixed array, JSON that is no array, text that is no JSON, or none. */
export const aStoredTextArb: fc.Arbitrary<string | null> = fc.oneof(
  aStoredEntriesArb.map((entries) => JSON.stringify(entries.map(({ entry }) => entry))),
  fc
    .jsonValue()
    .filter((value) => !Array.isArray(value))
    .map((value) => JSON.stringify(value)),
  fc.string().filter((text) => {
    try {
      JSON.parse(text);
      return false;
    } catch {
      return true;
    }
  }),
  fc.constant(null),
);

/** Valid remembered lists as `rememberList` stores them: at most the limit, each ID once. */
export const aRememberedListsArb: fc.Arbitrary<RememberedList[]> = fc.uniqueArray(
  aRememberedListArb,
  { selector: (list) => list.id, maxLength: MAX_REMEMBERED_LISTS, size: 'max' },
);

// --- Lists and loads (spec 003 US3) ---

type TaskList = components['schemas']['TaskList'];

/** A list title the API accepts: 1 to the list limit of graphemes, not blank after trimming. */
const aListTitleArb = fc
  .string({ unit: 'grapheme', minLength: 1, maxLength: LIST_TITLE_MAX_GRAPHEMES })
  .filter((title) => title.trim().length > 0);

/** A valid `TaskList`: 0 to `MAX_TASKS` tasks of that list at positions 1..n, each ID once. */
const aListArb: fc.Arbitrary<TaskList> = fc
  .record({
    id: fc.uuid(),
    title: aListTitleArb,
    createdAt: aLastUsedAtArb,
    tasks: fc.uniqueArray(aTaskArb, { selector: (task) => task.id, maxLength: MAX_TASKS }),
  })
  .map((list) => ({
    ...list,
    tasks: list.tasks.map((task, index) => ({ ...task, listId: list.id, position: index + 1 })),
  }));

/**
 * Tasks per list in UP-12. A late response needs two writes to the same task (a click, an
 * addition, or another user's change); with lists of up to `MAX_TASKS` tasks the fixed seed found
 * neither UP-12 bug within 100 runs (T050, measured 2026-12-07; see `LIST_ACTIONS_MAX`).
 */
const LIST_TASKS_MAX = 3;

/** Two lists with different IDs and no task in common, so the user can switch between them. */
export const aTwoListsArb: fc.Arbitrary<[TaskList, TaskList]> = fc
  .tuple(aListArb, aListArb)
  .filter(
    ([first, second]) =>
      first.id !== second.id &&
      second.tasks.every((task) => first.tasks.every((other) => other.id !== task.id)),
  )
  .map(
    (lists) =>
      lists.map((list) => ({ ...list, tasks: list.tasks.slice(0, LIST_TASKS_MAX) })) as [
        TaskList,
        TaskList,
      ],
  );

/** How the API answers one load of a list page (001 FR-009, FR-012, FR-014). */
export type LoadOutcome =
  | { kind: 'ok'; list: TaskList }
  | { kind: 'not-found' }
  | { kind: 'malformed' }
  | { kind: 'failed'; status: number }
  | { kind: 'network' };

/** Status of a server or proxy failure. */
const aServerErrorStatusArb = fc.integer({
  min: HTTP_STATUS.internalServerError,
  max: LAST_ERROR_STATUS,
});

const aLoadOutcomeArb: fc.Arbitrary<LoadOutcome> = fc.oneof(
  aListArb.map((list) => ({ kind: 'ok' as const, list })),
  fc.constant({ kind: 'not-found' as const }),
  fc.constant({ kind: 'malformed' as const }),
  aServerErrorStatusArb.map((status) => ({ kind: 'failed' as const, status })),
  fc.constant({ kind: 'network' as const }),
);

/** Loads of different lists the user opens one after another (spec 003 US3 #1–2). */
const LOADS_MIN = 2;
const LOADS_MAX = 4;

/** One opened list: its ID, how the API answers, and whether the answer comes before the next. */
export interface ListLoad {
  id: string;
  outcome: LoadOutcome;
  arrivesEarly: boolean;
}

/** Lists the user opens one after another, each ID once. */
export const aListLoadsArb: fc.Arbitrary<ListLoad[]> = fc.uniqueArray(
  fc.record({ id: fc.uuid(), outcome: aLoadOutcomeArb, arrivesEarly: fc.boolean() }),
  { selector: (load) => load.id, minLength: LOADS_MIN, maxLength: LOADS_MAX },
);

/** Actions on a loaded list page while replies are in flight (spec 003 US3 #3). */
export type ListAction =
  | { kind: 'toggle'; index: number }
  | { kind: 'other-user-toggle'; index: number }
  | { kind: 'add'; title: string }
  | { kind: 'other-user-add'; title: string }
  | { kind: 'reload' }
  | { kind: 'open-other-list' }
  | { kind: 'release' };

/**
 * Actions per generated sequence. A late response needs about six actions in one order (e.g. add,
 * release, another user's change, reload, two releases), so sequences use the whole range
 * (`size: 'max'`; the default size sets a smaller upper bound than `maxLength`, per
 * `ArrayConstraints.size`). Measured on 2026-12-07 with 100 runs, runs to the first failure on
 * the fixed seed: 20 with the version check dropped from `showTask` (6 of 30 seeds fail within 100
 * runs), 48 with `withNewer` dropped from `load` (23 of 30 seeds). 12 actions at the default size
 * found neither on the fixed seed.
 */
const LIST_ACTIONS_MAX = 24;

/**
 * Clicks on a task's checkbox, another user's change or addition of a task, task additions,
 * reloads of the list (leave it and open it again), opening the other list, and replies.
 */
export const aListActionsArb: fc.Arbitrary<ListAction[]> = fc.array(
  fc.oneof(
    fc.nat().map((index) => ({ kind: 'toggle' as const, index })),
    fc.nat().map((index) => ({ kind: 'other-user-toggle' as const, index })),
    aTaskTitleArb.map((title) => ({ kind: 'add' as const, title })),
    aTaskTitleArb.map((title) => ({ kind: 'other-user-add' as const, title })),
    fc.constant({ kind: 'reload' as const }),
    fc.constant({ kind: 'open-other-list' as const }),
    fc.constant({ kind: 'release' as const }),
  ),
  { minLength: 1, maxLength: LIST_ACTIONS_MAX, size: 'max' },
);

// --- Form text (spec 003 US4) ---

/** Text a user types in a title field: valid titles, blank text, and grapheme edge cases. */
export const aTitleTextArb: fc.Arbitrary<string> = fc.oneof(
  aTaskTitleArb,
  fc.constant(aBlankTitle()),
  fc.constantFrom(...graphemeEdgeCases()),
  fc.string(),
);

/** How the API answers one save of a title form (spec 003 US4 #1–3; research R8). */
export type FormOutcome = 'saved' | 'rejected' | 'failed' | 'lost';

export const aFormOutcomeArb: fc.Arbitrary<FormOutcome> = fc.constantFrom(
  'saved',
  'rejected',
  'failed',
  'lost',
);

/** Versions another user's changes can add before this page's request arrives. */
const OTHER_USER_CHANGES_MAX = 3;

/** How the API answers one status change of a task (spec 003 US4 #4–7; research R8). */
export type TaskOutcome =
  | { kind: 'stored' }
  | { kind: 'not-found' }
  | { kind: 'changed'; status: 'open' | 'done'; versionsAhead: number }
  | { kind: 'changed-no-current' }
  | { kind: 'failed'; lost: boolean };

export const aTaskOutcomeArb: fc.Arbitrary<TaskOutcome> = fc.oneof(
  fc.constant({ kind: 'stored' as const }),
  fc.constant({ kind: 'not-found' as const }),
  fc.record({
    kind: fc.constant('changed' as const),
    status: fc.constantFrom('open' as const, 'done' as const),
    versionsAhead: fc.integer({ min: 1, max: OTHER_USER_CHANGES_MAX }),
  }),
  fc.constant({ kind: 'changed-no-current' as const }),
  fc.boolean().map((lost) => ({ kind: 'failed' as const, lost })),
);
