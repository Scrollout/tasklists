import { flushSync } from 'svelte';
import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { HTTP_STATUS } from '../src/lib/problems';
import { m } from '../src/lib/paraglide/messages.js';
import ListPage from '../src/routes/lists/[listId]/+page.svelte';
import { page } from './pageState.svelte';
import { aList, aListTitle, aTask, aTaskTitle, jsonResponse, problemResponse } from './builders';
import { denyLocalStorage, stubFetch, stubFetchNetworkFailure } from './helpers';
import type { ListDto } from './builders';
import { loadYourLists } from '../src/lib/your-lists';

const LOADS_FOR_TWO_LISTS = 2;
vi.mock('$app/state', async () => import('./pageState.svelte'));

describe('list page', () => {
  beforeEach(() => {
    localStorage.clear();
    page.params.listId = 'list-id-under-test';
  });

  it('shows the other list when only the list ID changes', async () => {
    const listA = aList({ title: aListTitle() });
    const listB = aList({ title: aListTitle() });
    const byId: Record<string, ListDto> = { 'list-a': listA, 'list-b': listB };
    const mock = stubFetch((request) => {
      const id = new URL(request.url).pathname.split('/').pop() ?? '';
      return jsonResponse(HTTP_STATUS.ok, byId[id]);
    });
    page.params.listId = 'list-a';
    render(ListPage);
    expect(await screen.findByRole('heading', { level: 1, name: listA.title })).toBeTruthy();
    page.params.listId = 'list-b';
    flushSync();
    expect(await screen.findByRole('heading', { level: 1, name: listB.title })).toBeTruthy();
    expect(screen.queryByRole('heading', { level: 1, name: listA.title })).toBeNull();
    expect(mock).toHaveBeenCalledTimes(LOADS_FOR_TWO_LISTS);
  });

  it('drops a slow response of the list the user already left', async () => {
    const listA = aList({ title: aListTitle() });
    const listB = aList({ title: aListTitle() });
    let releaseA: () => void = () => undefined;
    const aGate = new Promise<void>((resolve) => (releaseA = resolve));
    stubFetch(async (request) => {
      if (new URL(request.url).pathname.endsWith('list-a')) {
        await aGate;
        return jsonResponse(HTTP_STATUS.ok, listA);
      }
      return jsonResponse(HTTP_STATUS.ok, listB);
    });
    page.params.listId = 'list-a';
    render(ListPage);
    flushSync();
    page.params.listId = 'list-b';
    flushSync();
    expect(await screen.findByRole('heading', { level: 1, name: listB.title })).toBeTruthy();
    releaseA();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(screen.queryByRole('heading', { level: 1, name: listA.title })).toBeNull();
    expect(screen.getByRole('heading', { level: 1, name: listB.title })).toBeTruthy();
  });

  it('shows the title and the empty-list message for a loaded empty list', async () => {
    const list = aList();
    stubFetch(() => jsonResponse(HTTP_STATUS.ok, list));
    render(ListPage);
    expect(await screen.findByRole('heading', { level: 1, name: list.title })).toBeTruthy();
    expect(screen.getByText(m.empty_list())).toBeTruthy();
  });

  it('shows tasks in position order with their status and no empty-list message', async () => {
    const second = aTask({ title: aTaskTitle(), position: 2, status: 'done' });
    const first = aTask({ title: aTaskTitle(), position: 1, status: 'open' });
    stubFetch(() => jsonResponse(HTTP_STATUS.ok, aList({ tasks: [first, second] })));
    render(ListPage);
    const items = await screen.findAllByRole('listitem');
    expect(items.map((item) => item.textContent)).toEqual([
      expect.stringContaining(first.title),
      expect.stringContaining(second.title),
    ]);
    expect(items[0].textContent).toContain(m.status_open());
    expect(items[1].textContent).toContain(m.status_done());
    expect(screen.queryByText(m.empty_list())).toBeNull();
  });

  it('shows list-not-found with a link home to create a new list', async () => {
    stubFetch(() => problemResponse('list-not-found', HTTP_STATUS.notFound));
    render(ListPage);
    expect(await screen.findByText(m.list_not_found())).toBeTruthy();
    const link = screen.getByRole('link', { name: m.create_new_list() });
    expect(link.getAttribute('href')).toBe('/');
    expect(screen.queryByText(m.empty_list())).toBeNull();
  });

  it('shows list-not-found for an address that is not a list ID (400 malformed-request)', async () => {
    stubFetch(() => problemResponse('malformed-request', HTTP_STATUS.badRequest));
    render(ListPage);
    expect(await screen.findByText(m.list_not_found())).toBeTruthy();
    expect(screen.getByRole('link', { name: m.create_new_list() }).getAttribute('href')).toBe('/');
    expect(screen.queryByRole('button', { name: m.try_again() })).toBeNull();
  });

  it('shows loading-failed with a retry button on 503, never the empty-list message', async () => {
    stubFetch(() => problemResponse('storage-unavailable', HTTP_STATUS.serviceUnavailable));
    render(ListPage);
    expect(await screen.findByText(m.loading_failed())).toBeTruthy();
    expect(screen.getByRole('button', { name: m.try_again() })).toBeTruthy();
    expect(screen.queryByText(m.empty_list())).toBeNull();
  });

  it('shows loading-failed on a network failure and retries on request', async () => {
    stubFetchNetworkFailure();
    render(ListPage);
    await screen.findByText(m.loading_failed());
    const list = aList();
    stubFetch(() => jsonResponse(HTTP_STATUS.ok, list));
    await userEvent.click(screen.getByRole('button', { name: m.try_again() }));
    expect(await screen.findByRole('heading', { level: 1, name: list.title })).toBeTruthy();
    expect(screen.queryByText(m.loading_failed())).toBeNull();
  });

  it('appends an added task at the end and hides the empty-list message', async () => {
    const list = aList();
    const title = aTaskTitle();
    stubFetch((request) =>
      request.method === 'POST'
        ? jsonResponse(HTTP_STATUS.created, aTask({ title, listId: list.id, position: 1 }))
        : jsonResponse(HTTP_STATUS.ok, list),
    );
    render(ListPage);
    await screen.findByText(m.empty_list());
    await userEvent.type(screen.getByLabelText(m.task_title_label()), title);
    await userEvent.click(screen.getByRole('button', { name: m.add_task_button() }));
    await waitFor(() => expect(screen.getByRole('listitem').textContent).toContain(title));
    expect(screen.queryByText(m.empty_list())).toBeNull();
  });

  it('shows a changed task in the same position with its new status', async () => {
    const first = aTask({ position: 1 });
    const second = aTask({ position: 2 });
    const done = { ...first, status: 'done' as const, version: first.version + 1 };
    stubFetch((request) =>
      request.method === 'PUT'
        ? jsonResponse(HTTP_STATUS.ok, done)
        : jsonResponse(HTTP_STATUS.ok, aList({ tasks: [first, second] })),
    );
    render(ListPage);
    await userEvent.click(
      await screen.findByRole('checkbox', { name: m.mark_done({ title: first.title }) }),
    );
    await screen.findByRole('checkbox', { name: m.mark_open({ title: first.title }) });
    const items = screen.getAllByRole('listitem');
    expect(items[0].textContent).toContain(first.title);
    expect(items[0].textContent).toContain(m.status_done());
    expect(items[1].textContent).toContain(second.title);
    expect(items[1].textContent).toContain(m.status_open());
  });
  it('remembers an opened list in this browser (FR-025)', async () => {
    const list = aList();
    stubFetch(() => jsonResponse(HTTP_STATUS.ok, list));
    render(ListPage);
    await screen.findByRole('heading', { level: 1, name: list.title });
    expect(loadYourLists()).toEqual([
      { id: list.id, title: list.title, lastUsedAt: expect.any(String) as string },
    ]);
  });

  it.each([
    ['list-not-found', HTTP_STATUS.notFound, m.list_not_found],
    ['storage-unavailable', HTTP_STATUS.serviceUnavailable, m.loading_failed],
  ] as const)('remembers nothing when loading ends in %s', async (slug, status, message) => {
    stubFetch(() => problemResponse(slug, status));
    render(ListPage);
    await screen.findByText(message());
    expect(loadYourLists()).toEqual([]);
  });

  it('shows the list when the browser does not allow storage (FR-029)', async () => {
    denyLocalStorage();
    const list = aList();
    stubFetch(() => jsonResponse(HTTP_STATUS.ok, list));
    render(ListPage);
    expect(await screen.findByRole('heading', { level: 1, name: list.title })).toBeTruthy();
  });
});
