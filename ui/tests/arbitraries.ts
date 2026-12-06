// Generators for generated-input tests (constitution Principle IX; spec 003, research R4).
// Shapes and bounds come from the generated API types, limits, and problem types; never literals.
import fc from 'fast-check';
import type { components } from '../src/lib/generated/api';
import { MAX_TASKS, TASK_TITLE_MAX_GRAPHEMES } from '../src/lib/generated/limits';
import { PROBLEM_SLUGS, PROBLEM_TYPE_BASE } from '../src/lib/generated/problems';
import { HTTP_STATUS } from '../src/lib/problems';

/** The one seed of every generated-input run (constitution Principle III; research R2). */
export const PROPERTY_SEED = 20_261_206;

/** Lowest and highest HTTP status of a failed save (spec 003 FR-001). */
const FIRST_ERROR_STATUS = HTTP_STATUS.badRequest;
export const LAST_ERROR_STATUS = 599;

type Task = components['schemas']['Task'];
type TaskStatus = Task['status'];
const TASK_STATUSES: readonly TaskStatus[] = ['open', 'done'];
const FIELD_ERROR_CODES = ['required', 'too-long', 'invalid-character'] as const;

/** A title the API accepts: 1 to the limit of graphemes, not blank after trimming. */
const aTitleArb = fc
  .string({ unit: 'grapheme', minLength: 1, maxLength: TASK_TITLE_MAX_GRAPHEMES })
  .filter((title) => title.trim().length > 0);

/** A positive integer, as the API sends for limits, waits, and versions. */
const aPositiveIntegerArb = fc.integer({ min: 1 });

/** A valid `Task` (`openapi/openapi.yaml`; research R6). */
export const aTaskArb: fc.Arbitrary<Task> = fc.record({
  id: fc.uuid(),
  listId: fc.uuid(),
  title: aTitleArb,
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
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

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
