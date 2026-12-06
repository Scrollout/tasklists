import type { ApiResult } from '#lib/api/client.ts';
import { MAX_TASKS } from '#lib/generated/limits.ts';
import { m } from '#lib/paraglide/messages.js';
import { HTTP_STATUS } from '#lib/problems.ts';

const FALLBACK_WAIT_SECONDS = 1;

/** `value` if it is a positive integer (as the API contract states), else `fallback`. */
function positiveIntegerOr(value: unknown, fallback: number): number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0 ? value : fallback;
}

/**
 * User-facing message for a failed write. `titleMax` is the field's grapheme limit;
 * `savingFailed` says what is kept when nothing was stored (the entered text by default).
 */
export function writeFailureMessage(
  result: Exclude<ApiResult<unknown>, { kind: 'ok' }>,
  titleMax: number,
  savingFailed: () => string = m.saving_failed,
): string {
  if (result.kind === 'network') return savingFailed();
  const { problem } = result;
  switch (problem.slug) {
    case 'validation-failed': {
      const error = problem.errors[0];
      if (error?.code === 'required') return m.title_required();
      if (error?.code === 'too-long') {
        // A limit outside the contract (not a positive integer) falls back to the field's own (FR-002).
        return m.title_too_long({ max: positiveIntegerOr(error.limit, titleMax) });
      }
      if (error?.code === 'invalid-character') return m.title_invalid_character();
      return m.request_rejected();
    }
    case 'payload-too-large':
      return m.title_too_long({ max: titleMax });
    case 'rate-limited':
      // A wait outside the contract (not a positive integer) falls back to 1 second (FR-003).
      return m.too_many_requests({
        seconds: positiveIntegerOr(problem.retryAfterSeconds, FALLBACK_WAIT_SECONDS),
      });
    case 'list-full':
      return m.list_full({ max: MAX_TASKS });
    case 'list-not-found':
      return m.list_not_found();
    case 'task-not-found':
      return m.task_not_found();
    case 'task-changed':
      // Reached only without `currentTask` (the API always sends it): nothing to show or resend.
      return m.task_changed_reload();
    case 'storage-unavailable':
      return savingFailed();
    default:
      return isTransient(problem.status) ? savingFailed() : m.request_rejected();
  }
}

/** Request timeouts and server or proxy errors: the change may not be stored, and a retry with
 * the same idempotency key cannot store it twice. */
function isTransient(status: number): boolean {
  return status === HTTP_STATUS.requestTimeout || status >= HTTP_STATUS.internalServerError;
}
