import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import TaskItem from '../src/lib/components/TaskItem.svelte';
import { HTTP_STATUS } from '../src/lib/problems';
import { m } from '../src/lib/paraglide/messages.js';
import { aTask, bareResponse, jsonResponse, problemResponse, type TaskDto } from './builders';
import { describedText, stubFetch, stubFetchNetworkFailure } from './helpers';

const SECONDS = 7;
const NEXT_VERSION = 1;

/** Renders one task; `onChanged` feeds the stored task back, as the list page does. */
function setup(task: TaskDto) {
  const onChanged = vi.fn();
  const view = render(TaskItem, { task, onChanged });
  onChanged.mockImplementation((changed: TaskDto) => view.rerender({ task: changed, onChanged }));
  return { onChanged };
}

const checkboxFor = (task: TaskDto) =>
  screen.getByRole<HTMLInputElement>('checkbox', {
    name:
      task.status === 'open'
        ? m.mark_done({ title: task.title })
        : m.mark_open({ title: task.title }),
  });

const changedTo = (task: TaskDto, status: TaskDto['status']): TaskDto => ({
  ...task,
  status,
  version: task.version + NEXT_VERSION,
});

describe('TaskItem', () => {
  it('shows the title, the status, and a labeled checkbox', () => {
    const open = aTask();
    setup(open);
    expect(screen.getByText(open.title)).toBeTruthy();
    expect(screen.getByText(m.status_open())).toBeTruthy();
    expect(checkboxFor(open).checked).toBe(false);
  });

  it('shows a done task as checked', () => {
    const done = aTask({ status: 'done' });
    setup(done);
    expect(screen.getByText(m.status_done())).toBeTruthy();
    expect(checkboxFor(done).checked).toBe(true);
  });

  it('marks an open task done with If-Match and an Idempotency-Key', async () => {
    const open = aTask();
    const done = changedTo(open, 'done');
    const fetchMock = stubFetch(() => jsonResponse(HTTP_STATUS.ok, done));
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await waitFor(() => expect(onChanged).toHaveBeenCalledWith(done));
    expect(checkboxFor(done).checked).toBe(true);
    expect(screen.getByText(m.status_done())).toBeTruthy();
    const request = fetchMock.mock.calls[0][0] as Request;
    expect(request.method).toBe('PUT');
    expect(new URL(request.url).pathname).toBe(
      `/api/v1/lists/${open.listId}/tasks/${open.id}/status`,
    );
    expect(request.headers.get('If-Match')).toBe(`"${open.version}"`);
    expect(request.headers.get('Idempotency-Key')).toBeTruthy();
    expect(await request.clone().json()).toEqual({ status: 'done' });
  });

  it('marks a done task open', async () => {
    const done = changedTo(aTask(), 'done');
    const open = changedTo(done, 'open');
    const fetchMock = stubFetch(() => jsonResponse(HTTP_STATUS.ok, open));
    const { onChanged } = setup(done);
    await userEvent.click(checkboxFor(done));
    await waitFor(() => expect(onChanged).toHaveBeenCalledWith(open));
    expect(checkboxFor(open).checked).toBe(false);
    const request = fetchMock.mock.calls[0][0] as Request;
    expect(request.headers.get('If-Match')).toBe(`"${done.version}"`);
    expect(await request.clone().json()).toEqual({ status: 'open' });
  });

  it('on 412 shows the current task and the "changed by another user" notice', async () => {
    const open = aTask();
    const current = changedTo(open, 'done');
    stubFetch(() =>
      problemResponse('task-changed', HTTP_STATUS.preconditionFailed, { currentTask: current }),
    );
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await screen.findByText(m.changed_by_another_user());
    expect(onChanged).toHaveBeenCalledWith(current);
    const checkbox = checkboxFor(current);
    expect(checkbox.checked).toBe(true);
    expect(describedText(checkbox)).toContain(m.changed_by_another_user());
    // SC-005: the notice says what to do next.
    expect(m.changed_by_another_user()).toContain('Change it again');
    expect(screen.queryByRole('button', { name: m.try_again() })).toBeNull();
  });

  it('on 412 without a current task offers no retry and says to reload the list', async () => {
    // A resend carries the same stale version, so it could never succeed.
    stubFetch(() => problemResponse('task-changed', HTTP_STATUS.preconditionFailed));
    const open = aTask();
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await screen.findByText(m.task_changed_reload());
    // SC-005: the message says what to do next.
    expect(m.task_changed_reload()).toContain('Reload the list');
    expect(onChanged).not.toHaveBeenCalled();
    expect(checkboxFor(open).checked).toBe(false);
    expect(screen.queryByRole('button', { name: m.try_again() })).toBeNull();
  });

  it('on 404 task-not-found keeps the previous status and says to reload the list', async () => {
    stubFetch(() => problemResponse('task-not-found', HTTP_STATUS.notFound));
    const open = aTask();
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await screen.findByText(m.task_not_found());
    expect(screen.queryByText(m.request_rejected())).toBeNull();
    // SC-005: the message says what to do next.
    expect(m.task_not_found()).toContain('Reload the list');
    expect(onChanged).not.toHaveBeenCalled();
    expect(checkboxFor(open).checked).toBe(false);
    expect(describedText(checkboxFor(open))).toContain(m.task_not_found());
    expect(screen.queryByRole('button', { name: m.try_again() })).toBeNull();
  });

  it('on 503 keeps the previous status and offers try-again with the same request', async () => {
    const open = aTask();
    const done = changedTo(open, 'done');
    let calls = 0;
    const fetchMock = stubFetch(() => {
      calls += 1;
      return calls === 1
        ? problemResponse('storage-unavailable', HTTP_STATUS.serviceUnavailable)
        : jsonResponse(HTTP_STATUS.ok, done);
    });
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await screen.findByText(m.status_saving_failed());
    expect(onChanged).not.toHaveBeenCalled();
    expect(checkboxFor(open).checked).toBe(false);
    expect(screen.getByText(m.status_open())).toBeTruthy();
    expect(describedText(checkboxFor(open))).toContain(m.status_saving_failed());

    await userEvent.click(screen.getByRole('button', { name: m.try_again() }));
    await waitFor(() => expect(onChanged).toHaveBeenCalledWith(done));
    expect(screen.queryByText(m.status_saving_failed())).toBeNull();
    expect(screen.queryByRole('button', { name: m.try_again() })).toBeNull();
    const [first, retry] = fetchMock.mock.calls.map(([r]) => r as Request);
    expect(retry.headers.get('Idempotency-Key')).toBe(first.headers.get('Idempotency-Key'));
    expect(retry.headers.get('If-Match')).toBe(first.headers.get('If-Match'));
    expect(await retry.clone().json()).toEqual(await first.clone().json());
  });

  it.each([
    ['a network failure', stubFetchNetworkFailure],
    ['a proxy error', () => stubFetch(() => bareResponse(HTTP_STATUS.badGateway))],
  ])('on %s keeps the previous status and shows saving failed', async (_, stub) => {
    stub();
    const done = aTask({ status: 'done' });
    const { onChanged } = setup(done);
    await userEvent.click(checkboxFor(done));
    await screen.findByText(m.status_saving_failed());
    expect(onChanged).not.toHaveBeenCalled();
    expect(checkboxFor(done).checked).toBe(true);
    expect(screen.getByRole('button', { name: m.try_again() })).toBeTruthy();
  });

  it('on 429 shows the seconds to wait and keeps the previous status', async () => {
    stubFetch(() =>
      problemResponse('rate-limited', HTTP_STATUS.tooManyRequests, { retryAfterSeconds: SECONDS }),
    );
    const open = aTask();
    setup(open);
    await userEvent.click(checkboxFor(open));
    await screen.findByText(m.too_many_requests({ seconds: SECONDS }));
    expect(checkboxFor(open).checked).toBe(false);
  });

  it('sends one request while a change is saving', async () => {
    const open = aTask();
    let release: (response: Response) => void = () => undefined;
    const fetchMock = stubFetch(() => new Promise<Response>((resolve) => (release = resolve)));
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await userEvent.click(checkboxFor(open));
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(checkboxFor(open).checked).toBe(false);
    const done = changedTo(open, 'done');
    release(jsonResponse(HTTP_STATUS.ok, done));
    await waitFor(() => expect(onChanged).toHaveBeenCalledWith(done));
  });

  it('uses a new key for a new change after success', async () => {
    const open = aTask();
    const done = changedTo(open, 'done');
    const reopened = changedTo(done, 'open');
    let calls = 0;
    const fetchMock = stubFetch(() => {
      calls += 1;
      return jsonResponse(HTTP_STATUS.ok, calls === 1 ? done : reopened);
    });
    const { onChanged } = setup(open);
    await userEvent.click(checkboxFor(open));
    await waitFor(() => expect(onChanged).toHaveBeenCalledWith(done));
    await userEvent.click(checkboxFor(done));
    await waitFor(() => expect(onChanged).toHaveBeenCalledWith(reopened));
    const [first, second] = fetchMock.mock.calls.map(([r]) => r as Request);
    expect(second.headers.get('Idempotency-Key')).not.toBe(first.headers.get('Idempotency-Key'));
    expect(second.headers.get('If-Match')).toBe(`"${done.version}"`);
  });
});
