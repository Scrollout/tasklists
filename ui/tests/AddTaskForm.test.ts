import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import AddTaskForm from '../src/lib/components/AddTaskForm.svelte';
import { MAX_TASKS, TASK_TITLE_MAX_GRAPHEMES } from '../src/lib/generated/limits';
import { HTTP_STATUS } from '../src/lib/problems';
import { m } from '../src/lib/paraglide/messages.js';
import {
  aTask,
  aTaskTitle,
  bareResponse,
  blankProblemResponse,
  graphemeEdgeCasesTitle,
  jsonResponse,
  problemResponse,
} from './builders';
import { describedText, stubFetch, stubFetchNetworkFailure } from './helpers';

const CALLS_AFTER_SECOND_SUCCESS = 2;
const SECONDS = 9;
const LIST_ID = 'list-id-under-test';

function setup() {
  const onAdded = vi.fn();
  render(AddTaskForm, { listId: LIST_ID, onAdded });
  const input = screen.getByLabelText<HTMLInputElement>(m.task_title_label());
  const submit = () => userEvent.click(screen.getByRole('button', { name: m.add_task_button() }));
  return { onAdded, input, submit };
}

describe('AddTaskForm', () => {
  it('shows a live counter against the generated limit', async () => {
    const { input } = setup();
    expect(describedText(input)).toContain(m.counter({ count: 0, max: TASK_TITLE_MAX_GRAPHEMES }));
    const text = graphemeEdgeCasesTitle();
    await userEvent.type(input, text.value);
    expect(describedText(input)).toContain(
      m.counter({ count: text.graphemes, max: TASK_TITLE_MAX_GRAPHEMES }),
    );
  });

  it('posts to the list, hands the task to the page, and clears the field', async () => {
    const title = aTaskTitle();
    const task = aTask({ title, listId: LIST_ID });
    const fetchMock = stubFetch(() => jsonResponse(HTTP_STATUS.created, task));
    const { input, submit, onAdded } = setup();
    await userEvent.type(input, title);
    await submit();
    await waitFor(() => expect(onAdded).toHaveBeenCalledWith(task));
    expect(input.value).toBe('');
    const request = fetchMock.mock.calls[0][0] as Request;
    expect(new URL(request.url).pathname).toBe(`/api/v1/lists/${LIST_ID}/tasks`);
    expect(request.headers.get('Idempotency-Key')).toBeTruthy();
    expect(await request.clone().json()).toEqual({ title });
  });

  it('keeps the text and shows "title required" on 422 required', async () => {
    stubFetch(() =>
      problemResponse('validation-failed', HTTP_STATUS.unprocessable, {
        errors: [{ field: 'title', code: 'required' }],
      }),
    );
    const { input, submit, onAdded } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.title_required());
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(m.title_required());
    expect(onAdded).not.toHaveBeenCalled();
  });

  it('shows the limit on 422 too-long', async () => {
    stubFetch(() =>
      problemResponse('validation-failed', HTTP_STATUS.unprocessable, {
        errors: [{ field: 'title', code: 'too-long', limit: TASK_TITLE_MAX_GRAPHEMES }],
      }),
    );
    const { input, submit } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    const message = m.title_too_long({ max: TASK_TITLE_MAX_GRAPHEMES });
    await screen.findByText(message);
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(message);
  });

  it('shows "list is full" on 409 and keeps the text', async () => {
    stubFetch(() => problemResponse('list-full', HTTP_STATUS.conflict));
    const { input, submit } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    const message = m.list_full({ max: MAX_TASKS });
    await screen.findByText(message);
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(message);
  });

  it('shows "list not found" on 404', async () => {
    stubFetch(() => problemResponse('list-not-found', HTTP_STATUS.notFound));
    const { input, submit } = setup();
    await userEvent.type(input, aTaskTitle());
    await submit();
    expect(await screen.findByText(m.list_not_found())).toBeTruthy();
  });

  it('shows the seconds to wait on 429 and keeps the text', async () => {
    stubFetch(() =>
      problemResponse('rate-limited', HTTP_STATUS.tooManyRequests, { retryAfterSeconds: SECONDS }),
    );
    const { input, submit } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    const message = m.too_many_requests({ seconds: SECONDS });
    await screen.findByText(message);
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(message);
  });

  it('shows "saving failed" on 503 and keeps the text', async () => {
    stubFetch(() => problemResponse('storage-unavailable', HTTP_STATUS.serviceUnavailable));
    const { input, submit } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.saving_failed());
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(m.saving_failed());
  });

  it.each([
    ['a request timeout (408 about:blank)', () => blankProblemResponse(HTTP_STATUS.requestTimeout)],
    ['a proxy error (502 without a problem body)', () => bareResponse(HTTP_STATUS.badGateway)],
    [
      'a proxy timeout (504 without a problem body)',
      () => bareResponse(HTTP_STATUS.gatewayTimeout),
    ],
  ])('shows "saving failed" on %s and keeps the text', async (_, response) => {
    stubFetch(response);
    const { input, submit } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.saving_failed());
    expect(input.value).toBe(text);
  });

  it('shows "saving failed" on a network failure and keeps the text', async () => {
    stubFetchNetworkFailure();
    const { input, submit } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.saving_failed());
    expect(input.value).toBe(text);
  });

  it('resends with the same key after a lost response, and a new key after success', async () => {
    let calls = 0;
    const fetchMock = stubFetch(() => {
      calls += 1;
      if (calls === 1) throw new TypeError('Failed to fetch');
      return jsonResponse(HTTP_STATUS.created, aTask());
    });
    const { input, submit, onAdded } = setup();
    const text = aTaskTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.saving_failed());
    await submit();
    await waitFor(() => expect(onAdded).toHaveBeenCalledTimes(1));
    await userEvent.type(input, text);
    await submit();
    await waitFor(() => expect(onAdded).toHaveBeenCalledTimes(CALLS_AFTER_SECOND_SUCCESS));
    const keys = fetchMock.mock.calls.map(([r]) => (r as Request).headers.get('Idempotency-Key'));
    const [first, retry, next] = keys;
    expect(retry).toBe(first);
    expect(next).not.toBe(retry);
  });
});
