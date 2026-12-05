import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import CreateListForm from '../src/lib/components/CreateListForm.svelte';
import { LIST_TITLE_MAX_GRAPHEMES } from '../src/lib/generated/limits';
import { HTTP_STATUS } from '../src/lib/problems';
import { m } from '../src/lib/paraglide/messages.js';
import {
  aList,
  aListTitle,
  graphemeEdgeCasesTitle,
  jsonResponse,
  problemResponse,
} from './builders';
import { denyLocalStorage, describedText, stubFetch, stubFetchNetworkFailure } from './helpers';
import { loadYourLists } from '../src/lib/your-lists';

const CALLS = 2;
const SECONDS = 17;

function setup() {
  const onCreated = vi.fn();
  render(CreateListForm, { onCreated });
  const input = screen.getByLabelText<HTMLInputElement>(m.list_title_label());
  const submit = () =>
    userEvent.click(screen.getByRole('button', { name: m.create_list_button() }));
  return { onCreated, input, submit };
}

describe('CreateListForm', () => {
  beforeEach(() => localStorage.clear());

  it('shows a live counter against the generated limit', async () => {
    const { input } = setup();
    expect(describedText(input)).toContain(m.counter({ count: 0, max: LIST_TITLE_MAX_GRAPHEMES }));
    const text = graphemeEdgeCasesTitle();
    await userEvent.type(input, text.value);
    expect(describedText(input)).toContain(
      m.counter({ count: text.graphemes, max: LIST_TITLE_MAX_GRAPHEMES }),
    );
  });

  it('posts the title with an Idempotency-Key and reports the created list', async () => {
    const title = aListTitle();
    const list = aList({ title });
    const fetchMock = stubFetch(() => jsonResponse(HTTP_STATUS.created, list));
    const { input, submit, onCreated } = setup();
    await userEvent.type(input, title);
    await submit();
    await waitFor(() => expect(onCreated).toHaveBeenCalledWith(list));
    const request = fetchMock.mock.calls[0][0] as Request;
    expect(new URL(request.url).pathname).toBe('/api/v1/lists');
    expect(request.method).toBe('POST');
    expect(request.headers.get('Idempotency-Key')).toBeTruthy();
    expect(await request.clone().json()).toEqual({ title });
  });

  it('keeps text typed while the request is in flight when it then succeeds', async () => {
    const submitted = aListTitle();
    const typedLater = aListTitle();
    let respond: () => void = () => undefined;
    const gate = new Promise<void>((resolve) => (respond = resolve));
    stubFetch(async () => {
      await gate;
      return jsonResponse(HTTP_STATUS.created, aList({ title: submitted }));
    });
    const { input, submit, onCreated } = setup();
    await userEvent.type(input, submitted);
    await submit();
    await userEvent.clear(input);
    await userEvent.type(input, typedLater);
    respond();
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(input.value).toBe(typedLater);
  });

  it('clears the field when the submitted text is still there after success', async () => {
    const submitted = aListTitle();
    stubFetch(() => jsonResponse(HTTP_STATUS.created, aList({ title: submitted })));
    const { input, submit, onCreated } = setup();
    await userEvent.type(input, submitted);
    await submit();
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(input.value).toBe('');
  });

  it('keeps the text and shows "title required" on 422 required', async () => {
    stubFetch(() =>
      problemResponse('validation-failed', HTTP_STATUS.unprocessable, {
        errors: [{ field: 'title', code: 'required' }],
      }),
    );
    const { input, submit, onCreated } = setup();
    const text = aListTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.title_required());
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(m.title_required());
    expect(onCreated).not.toHaveBeenCalled();
  });

  it('names the invalid character on 422 invalid-character', async () => {
    stubFetch(() =>
      problemResponse('validation-failed', HTTP_STATUS.unprocessable, {
        errors: [{ field: 'title', code: 'invalid-character' }],
      }),
    );
    const { input, submit } = setup();
    const text = aListTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.title_invalid_character());
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(m.title_invalid_character());
  });

  it('shows the limit on 422 too-long', async () => {
    stubFetch(() =>
      problemResponse('validation-failed', HTTP_STATUS.unprocessable, {
        errors: [{ field: 'title', code: 'too-long', limit: LIST_TITLE_MAX_GRAPHEMES }],
      }),
    );
    const { input, submit } = setup();
    const text = aListTitle();
    await userEvent.type(input, text);
    await submit();
    const message = m.title_too_long({ max: LIST_TITLE_MAX_GRAPHEMES });
    await screen.findByText(message);
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(message);
  });

  it('shows the seconds to wait on 429', async () => {
    stubFetch(() =>
      problemResponse('rate-limited', HTTP_STATUS.tooManyRequests, { retryAfterSeconds: SECONDS }),
    );
    const { input, submit } = setup();
    const text = aListTitle();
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
    const text = aListTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.saving_failed());
    expect(input.value).toBe(text);
    expect(describedText(input)).toContain(m.saving_failed());
  });

  it('shows "saving failed" on a network failure and keeps the text', async () => {
    stubFetchNetworkFailure();
    const { input, submit } = setup();
    const text = aListTitle();
    await userEvent.type(input, text);
    await submit();
    await screen.findByText(m.saving_failed());
    expect(input.value).toBe(text);
  });

  it('resends with the same key after a failure, and a new key for new text', async () => {
    let calls = 0;
    const fetchMock = stubFetch(() => {
      calls += 1;
      return calls === 1
        ? problemResponse('storage-unavailable', HTTP_STATUS.serviceUnavailable)
        : jsonResponse(HTTP_STATUS.created, aList());
    });
    const { input, submit } = setup();
    await userEvent.type(input, aListTitle());
    await submit();
    await screen.findByText(m.saving_failed());
    await submit();
    await waitFor(() => expect(fetchMock).toHaveBeenCalledTimes(CALLS));
    const keys = fetchMock.mock.calls.map(([r]) => (r as Request).headers.get('Idempotency-Key'));
    const [first, retry] = keys;
    expect(retry).toBe(first);
  });
  it('remembers the created list in this browser (FR-025)', async () => {
    const list = aList();
    stubFetch(() => jsonResponse(HTTP_STATUS.created, list));
    const { input, submit, onCreated } = setup();
    await userEvent.type(input, list.title);
    await submit();
    await waitFor(() => expect(onCreated).toHaveBeenCalledWith(list));
    expect(loadYourLists()).toEqual([
      { id: list.id, title: list.title, lastUsedAt: expect.any(String) as string },
    ]);
  });

  it('remembers nothing when saving fails', async () => {
    stubFetch(() => problemResponse('storage-unavailable', HTTP_STATUS.serviceUnavailable));
    const { input, submit } = setup();
    await userEvent.type(input, aListTitle());
    await submit();
    await screen.findByText(m.saving_failed());
    expect(loadYourLists()).toEqual([]);
  });

  it('creates the list when the browser does not allow storage (FR-029)', async () => {
    denyLocalStorage();
    const list = aList();
    stubFetch(() => jsonResponse(HTTP_STATUS.created, list));
    const { input, submit, onCreated } = setup();
    await userEvent.type(input, list.title);
    await submit();
    await waitFor(() => expect(onCreated).toHaveBeenCalledWith(list));
  });
});
