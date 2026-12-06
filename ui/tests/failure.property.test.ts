import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { addTask, setTaskStatus } from '../src/lib/api/client';
import { writeFailureMessage } from '../src/lib/failure';
import { MAX_TASKS, TASK_TITLE_MAX_GRAPHEMES } from '../src/lib/generated/limits';
import { PROBLEM_SLUGS, PROBLEM_TYPE_BASE } from '../src/lib/generated/problems';
import { m } from '../src/lib/paraglide/messages.js';
import { HTTP_STATUS } from '../src/lib/problems';
import {
  aBodyStatusArb,
  aFailedResponseArb,
  anErrorStatusArb,
  aProblemBodyArb,
  aRateLimitedWithoutValidWaitArb,
  aTaskArb,
  aTaskChangedWithInvalidTaskArb,
  aTooLongWithoutValidLimitArb,
  LAST_ERROR_STATUS,
  PROPERTY_SEED,
  responseOf,
  type FailedResponse,
} from './arbitraries';
import {
  clearUnstubbedFetchCalls,
  stubFetch,
  stubFetchNetworkFailure,
  unstubbedFetchCalls,
} from './helpers';

/** A known-false property fails first at this value; shrinking must stop exactly here. */
const SMALLEST_FAILING = 10;
const UNSTUBBED_URL = 'https://tasklists.example/never-reached';

describe('Generated-input tool chain (spec 003 US1 #8, #9, #11)', () => {
  it('us1_08 every run uses the fixed seed', () => {
    expect(fc.readConfigureGlobal().seed).toBe(PROPERTY_SEED);
  });

  it('us1_09 a failure names the seed and the shortest failing input, and replays the same', () => {
    const knownFalse = fc.property(fc.integer(), (value) => value < SMALLEST_FAILING);
    const first = fc.check(knownFalse);
    const second = fc.check(knownFalse);
    expect(first.failed).toBe(true);
    expect(first.seed).toBe(PROPERTY_SEED);
    expect(first.counterexample).toEqual([SMALLEST_FAILING]);
    expect(second.counterexample).toEqual(first.counterexample);
    expect(second.counterexamplePath).toBe(first.counterexamplePath);
    expect(() => fc.assert(knownFalse)).toThrow(
      new RegExp(`seed: ${PROPERTY_SEED}[^]*Counterexample: \\[${SMALLEST_FAILING}\\]`),
    );
  });

  it('us1_11 a fetch without a test stub is recorded, so the test fails', async () => {
    await expect(fetch(UNSTUBBED_URL)).rejects.toThrow();
    expect(unstubbedFetchCalls()).toEqual([UNSTUBBED_URL]);
    clearUnstubbedFetchCalls();
  });
});

/** Wait shown when a "rate limited" problem carries no usable wait (spec 003 FR-003). */
const SPEC_FALLBACK_WAIT_SECONDS = 1;
/** Generated failed responses sampled to check that every kind occurs (SC-001). */
const KIND_SAMPLE_SIZE = 1000;
/** Text that shows a value leaked into a message instead of a catalog entry. */
const LEAKED_VALUE = /undefined|NaN|\[object/;
const KNOWN_TYPES = new Set<string>(PROBLEM_SLUGS.map((slug) => `${PROBLEM_TYPE_BASE}${slug}`));

function isPositiveInteger(value: unknown): value is number {
  return Number.isInteger(value) && (value as number) > 0;
}

function bodyOf(failed: FailedResponse): unknown {
  return failed.kind === 'empty' ? undefined : failed.body;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** True if the body names a problem type from the API's list (`PROBLEM_SLUGS`). */
function namesKnownType(failed: FailedResponse): boolean {
  const body = bodyOf(failed);
  return isRecord(body) && typeof body.type === 'string' && KNOWN_TYPES.has(body.type);
}

/** Every message the catalog can produce for this response (research R5). */
function catalogMessages(failed: FailedResponse): Set<string> {
  const limits = [TASK_TITLE_MAX_GRAPHEMES];
  const waits = [SPEC_FALLBACK_WAIT_SECONDS];
  const body = bodyOf(failed);
  if (isRecord(body)) {
    if (Array.isArray(body.errors)) {
      for (const error of body.errors as unknown[]) {
        if (isRecord(error) && isPositiveInteger(error.limit)) limits.push(error.limit);
      }
    }
    if (isPositiveInteger(body.retryAfterSeconds)) waits.push(body.retryAfterSeconds);
  }
  return new Set([
    m.saving_failed(),
    m.title_required(),
    m.title_invalid_character(),
    m.request_rejected(),
    m.list_full({ max: MAX_TASKS }),
    m.list_not_found(),
    m.task_not_found(),
    m.task_changed_reload(),
    ...limits.map((max) => m.title_too_long({ max })),
    ...waits.map((seconds) => m.too_many_requests({ seconds })),
  ]);
}

/** The message a task save shows for this response, through the real client code. */
async function messageFor(
  failed: FailedResponse,
  task: { listId: string; title: string; id: string },
) {
  stubFetch(() => responseOf(failed));
  const result = await addTask(task.listId, task.title, task.id);
  expect(result.kind).not.toBe('ok');
  if (result.kind === 'ok') throw new Error('a failed response was read as a success');
  return writeFailureMessage(result, TASK_TITLE_MAX_GRAPHEMES);
}

const aTransientStatusArb = fc.oneof(
  fc.constant(HTTP_STATUS.requestTimeout),
  fc.integer({ min: HTTP_STATUS.internalServerError, max: LAST_ERROR_STATUS }),
);

describe('Failed saves always show a catalog message (spec 003 US1, FR-001)', () => {
  it('us1_01 generated failed responses include every kind', () => {
    const sample = fc.sample(aFailedResponseArb, KIND_SAMPLE_SIZE);
    const types = new Set(
      sample
        .map(bodyOf)
        .flatMap((body) => (isRecord(body) && typeof body.type === 'string' ? [body.type] : [])),
    );
    for (const type of KNOWN_TYPES) expect(types).toContain(type);
    expect([...types].some((type) => !KNOWN_TYPES.has(type))).toBe(true);
    expect(sample.some((failed) => failed.kind === 'json' || failed.kind === 'text')).toBe(true);
    expect(sample.some((failed) => failed.kind === 'empty')).toBe(true);
  });

  it('us1_01 any failed save shows a catalog message', async () => {
    await fc.assert(
      fc.asyncProperty(aFailedResponseArb, aTaskArb, async (failed, task) => {
        const message = await messageFor(failed, task);
        expect(message).not.toBe('');
        expect(message).not.toMatch(LEAKED_VALUE);
        expect(catalogMessages(failed)).toContain(message);
      }),
    );
  });

  it('us1_03 a timeout or server error without a known problem type shows that saving failed', async () => {
    await fc.assert(
      fc.asyncProperty(
        aFailedResponseArb.filter((failed) => !namesKnownType(failed)),
        aTransientStatusArb,
        aTaskArb,
        async (failed, status, task) => {
          expect(await messageFor({ ...failed, status }, task)).toBe(m.saving_failed());
        },
      ),
    );
  });

  it('us1_02 a save without a response shows that saving failed', async () => {
    await fc.assert(
      fc.asyncProperty(aTaskArb, async (task) => {
        stubFetchNetworkFailure();
        const result = await addTask(task.listId, task.title, task.id);
        expect(result.kind).toBe('network');
        if (result.kind === 'ok') throw new Error('no response was read as a success');
        expect(writeFailureMessage(result, TASK_TITLE_MAX_GRAPHEMES)).toBe(m.saving_failed());
      }),
    );
  });
});

describe('Responses outside the contract (spec 003 US1 #4–7, FR-002 to FR-005)', () => {
  it('us1_04 a "too long" error without a valid limit shows the field\'s own limit', async () => {
    await fc.assert(
      fc.asyncProperty(
        anErrorStatusArb,
        aTooLongWithoutValidLimitArb,
        aTaskArb,
        async (status, body, task) => {
          const message = await messageFor({ kind: 'broken-problem', status, body }, task);
          expect(message).toBe(m.title_too_long({ max: TASK_TITLE_MAX_GRAPHEMES }));
        },
      ),
    );
  });

  it('us1_05 a "rate limited" problem without a valid wait asks to wait 1 second', async () => {
    await fc.assert(
      fc.asyncProperty(
        anErrorStatusArb,
        aRateLimitedWithoutValidWaitArb,
        aTaskArb,
        async (status, body, task) => {
          const message = await messageFor({ kind: 'broken-problem', status, body }, task);
          expect(message).toBe(m.too_many_requests({ seconds: SPEC_FALLBACK_WAIT_SECONDS }));
        },
      ),
    );
  });

  it("us1_06 the body's status never changes the message", async () => {
    await fc.assert(
      fc.asyncProperty(
        anErrorStatusArb,
        aProblemBodyArb,
        aBodyStatusArb,
        aTaskArb,
        async (status, body, bodyStatus, task) => {
          const asSent = await messageFor({ kind: 'problem', status, body }, task);
          const restated = await messageFor(
            { kind: 'broken-problem', status, body: { ...body, status: bodyStatus } },
            task,
          );
          expect(restated).toBe(asSent);
        },
      ),
    );
  });

  it('us1_07 a "task changed" problem with an invalid current task carries no current task', async () => {
    await fc.assert(
      fc.asyncProperty(
        anErrorStatusArb,
        aTaskChangedWithInvalidTaskArb,
        aTaskArb,
        async (status, body, task) => {
          stubFetch(() => responseOf({ kind: 'broken-problem', status, body }));
          const result = await setTaskStatus(task, task.status, task.version, task.id);
          expect(result.kind).toBe('problem');
          if (result.kind !== 'problem') throw new Error('expected a problem');
          expect(result.problem.currentTask).toBeUndefined();
        },
      ),
    );
  });
});
