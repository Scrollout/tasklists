import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { addTask } from '../src/lib/api/client';
import TaskItem from '../src/lib/components/TaskItem.svelte';
import { writeFailureMessage } from '../src/lib/failure';
import { TASK_TITLE_MAX_GRAPHEMES } from '../src/lib/generated/limits';
import { m } from '../src/lib/paraglide/messages.js';
import { HTTP_STATUS } from '../src/lib/problems';
import { aTask, problemResponse, type TaskDto } from './builders';
import { describedText, stubFetch } from './helpers';

// Regression examples for responses outside the contract (spec 003 US1 #4–7, #10; FR-011).
// Each input is the shortest failing input the generated-input tests found (tasks.md T012).

/** The smallest negative number: a wait or limit that is not a positive integer. */
const SMALLEST_NEGATIVE = -Number.MIN_VALUE;
/** Wait shown when a "rate limited" problem carries no usable wait (spec 003 FR-003). */
const SPEC_FALLBACK_WAIT_SECONDS = 1;

async function messageForTaskSave(response: Response): Promise<string> {
  stubFetch(() => response);
  const task = aTask();
  const result = await addTask(task.listId, task.title, task.id);
  if (result.kind === 'ok') throw new Error('a failed response was read as a success');
  return writeFailureMessage(result, TASK_TITLE_MAX_GRAPHEMES);
}

describe('Responses outside the contract (spec 003 US1 #4–7)', () => {
  it('us1_04 a "too long" error with a negative limit shows the field\'s own limit', async () => {
    const message = await messageForTaskSave(
      problemResponse('validation-failed', HTTP_STATUS.badRequest, {
        errors: [{ field: '', code: 'too-long', limit: SMALLEST_NEGATIVE }],
      }),
    );
    expect(message).toBe(m.title_too_long({ max: TASK_TITLE_MAX_GRAPHEMES }));
  });

  it('us1_05 a "rate limited" problem with a negative wait asks to wait 1 second', async () => {
    const message = await messageForTaskSave(
      problemResponse('rate-limited', HTTP_STATUS.badRequest, {
        retryAfterSeconds: SMALLEST_NEGATIVE,
      }),
    );
    expect(message).toBe(m.too_many_requests({ seconds: SPEC_FALLBACK_WAIT_SECONDS }));
  });

  it('us1_06 a 400 whose body states 500 follows the HTTP status', async () => {
    const message = await messageForTaskSave(
      problemResponse('malformed-request', HTTP_STATUS.badRequest, {
        status: HTTP_STATUS.internalServerError,
      }),
    );
    expect(message).toBe(m.request_rejected());
  });

  it('us1_07 a "task changed" problem whose current task has no ID says to reload', async () => {
    const open = aTask();
    const currentTask: Partial<TaskDto> = aTask({ listId: open.listId });
    delete currentTask.id;
    stubFetch(() => problemResponse('task-changed', HTTP_STATUS.badRequest, { currentTask }));
    const onChanged = vi.fn();
    render(TaskItem, { task: open, onChanged });
    const checkbox = screen.getByRole<HTMLInputElement>('checkbox', {
      name: m.mark_done({ title: open.title }),
    });
    await userEvent.click(checkbox);
    await screen.findByText(m.task_changed_reload());
    expect(onChanged).not.toHaveBeenCalled();
    expect(checkbox.checked).toBe(false);
    expect(describedText(checkbox)).toContain(m.task_changed_reload());
    expect(screen.queryByRole('button', { name: m.try_again() })).toBeNull();
  });
});
