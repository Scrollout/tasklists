import { flushSync } from 'svelte';
import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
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
  // Shortest failing input of UP-12 (spec 003 FR-007, FR-011): change, reload, change again,
  // then the newer response arrives before the older one.
  it('keeps the newer status when an older status response arrives after a reload', async () => {
    const list = aList({ id: 'list-a' });
    let stored = aTask({ listId: list.id });
    list.tasks = [stored];
    const replies: (() => void)[] = [];
    stubFetch((request) => {
      if (request.method === 'GET') {
        return new URL(request.url).pathname.endsWith(list.id)
          ? jsonResponse(HTTP_STATUS.ok, { ...list, tasks: [stored] })
          : problemResponse('list-not-found', HTTP_STATUS.notFound);
      }
      // Stored on arrival; the response waits until the test releases it.
      stored = {
        ...stored,
        status: stored.status === 'open' ? 'done' : 'open',
        version: stored.version + 1,
      };
      const reply = jsonResponse(HTTP_STATUS.ok, stored);
      return new Promise<Response>((resolve) => replies.push(() => resolve(reply)));
    });
    page.params.listId = list.id;
    render(ListPage);
    await userEvent.click(
      await screen.findByRole('checkbox', { name: m.mark_done({ title: stored.title }) }),
    );
    page.params.listId = 'list-b';
    flushSync();
    await screen.findByRole('heading', { level: 1, name: m.list_not_found() });
    page.params.listId = list.id;
    flushSync();
    await userEvent.click(
      await screen.findByRole('checkbox', { name: m.mark_open({ title: stored.title }) }),
    );
    const [older, newer] = replies;
    newer();
    await screen.findByRole('checkbox', { name: m.mark_done({ title: stored.title }) });
    older();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(
      screen.getByRole('checkbox', { name: m.mark_done({ title: stored.title }) }),
    ).toBeTruthy();
  });

  // Shortest failing input of UP-12 (spec 003 FR-007, FR-011): add, reload, then the add's
  // response arrives.
  it('shows an added task once when its response arrives after a reload', async () => {
    // A task shown twice makes Svelte throw `each_key_duplicate` while it updates the page, before
    // the DOM changes: the test records what is thrown, so it fails on its own result.
    const thrown: unknown[] = [];
    const record = (error: unknown) => thrown.push(error);
    process.on('uncaughtException', record);
    onTestFinished(() => {
      process.off('uncaughtException', record);
    });
    const list = aList({ id: 'list-a' });
    const added = aTask({ listId: list.id });
    let replyAdd: () => void = () => undefined;
    stubFetch((request) => {
      if (request.method === 'POST') {
        // Stored on arrival; the response waits until the test releases it.
        list.tasks = [added];
        const reply = jsonResponse(HTTP_STATUS.created, added);
        return new Promise<Response>((resolve) => (replyAdd = () => resolve(reply)));
      }
      return new URL(request.url).pathname.endsWith(list.id)
        ? jsonResponse(HTTP_STATUS.ok, list)
        : problemResponse('list-not-found', HTTP_STATUS.notFound);
    });
    page.params.listId = list.id;
    render(ListPage);
    await userEvent.type(await screen.findByLabelText(m.task_title_label()), added.title);
    await userEvent.click(screen.getByRole('button', { name: m.add_task_button() }));
    page.params.listId = 'list-b';
    flushSync();
    await screen.findByRole('heading', { level: 1, name: m.list_not_found() });
    page.params.listId = list.id;
    flushSync();
    await screen.findByRole('checkbox', { name: m.mark_done({ title: added.title }) });
    replyAdd();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(
      screen.getAllByRole('checkbox', { name: m.mark_done({ title: added.title }) }),
    ).toHaveLength(1);
    expect(thrown).toEqual([]);
  });

  // Shortest failing input of UP-12 (spec 003 US3 #1, FR-007, FR-011): change a task of list A,
  // open list B, then A's response arrives. An add's late response is the same case.
  it.each(['status change', 'addition'] as const)(
    'never shows a task of the list the user left when its %s response arrives late',
    async (kind) => {
      const listA = aList({ id: 'list-a' });
      const listB = aList({ id: 'list-b' });
      const task = aTask({ listId: listA.id });
      if (kind === 'status change') listA.tasks = [task];
      let reply: () => void = () => undefined;
      stubFetch((request) => {
        if (request.method === 'GET') {
          return jsonResponse(HTTP_STATUS.ok, request.url.endsWith(listA.id) ? listA : listB);
        }
        const response =
          kind === 'status change'
            ? jsonResponse(HTTP_STATUS.ok, { ...task, status: 'done', version: task.version + 1 })
            : jsonResponse(HTTP_STATUS.created, task);
        return new Promise<Response>((resolve) => (reply = () => resolve(response)));
      });
      page.params.listId = listA.id;
      render(ListPage);
      if (kind === 'status change') {
        await userEvent.click(
          await screen.findByRole('checkbox', { name: m.mark_done({ title: task.title }) }),
        );
      } else {
        await userEvent.type(await screen.findByLabelText(m.task_title_label()), task.title);
        await userEvent.click(screen.getByRole('button', { name: m.add_task_button() }));
      }
      page.params.listId = listB.id;
      flushSync();
      await screen.findByRole('heading', { level: 1, name: listB.title });
      reply();
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(screen.queryByText(task.title)).toBeNull();
    },
  );

  // Shortest failing input of UP-12 (spec 003 FR-007, Edge Cases, FR-011): change a task, reload;
  // the load is answered before the change is stored, and arrives after the change's response.
  it('keeps a changed status when a reload answered before the change arrives after it', async () => {
    const list = aList({ id: 'list-a' });
    let stored = aTask({ listId: list.id });
    let loads = 0;
    let storeChange: () => void = () => undefined;
    let deliverLoad: () => void = () => undefined;
    stubFetch((request) => {
      if (request.method !== 'GET') {
        // The change reaches the server only when the test lets it.
        return new Promise<Response>(
          (resolve) =>
            (storeChange = () => {
              stored = { ...stored, status: 'done', version: stored.version + 1 };
              resolve(jsonResponse(HTTP_STATUS.ok, stored));
            }),
        );
      }
      if (!request.url.endsWith(list.id)) {
        return problemResponse('list-not-found', HTTP_STATUS.notFound);
      }
      loads += 1;
      // Built now, with the tasks as stored now; the reload's response waits for the test.
      const response = jsonResponse(HTTP_STATUS.ok, { ...list, tasks: [stored] });
      if (loads === 1) return response;
      return new Promise<Response>((resolve) => (deliverLoad = () => resolve(response)));
    });
    page.params.listId = list.id;
    render(ListPage);
    await userEvent.click(
      await screen.findByRole('checkbox', { name: m.mark_done({ title: stored.title }) }),
    );
    page.params.listId = 'list-b';
    flushSync();
    await screen.findByRole('heading', { level: 1, name: m.list_not_found() });
    page.params.listId = list.id;
    flushSync();
    await new Promise((resolve) => setTimeout(resolve, 0));
    storeChange();
    await new Promise((resolve) => setTimeout(resolve, 0));
    deliverLoad();
    await screen.findByRole('heading', { level: 1, name: list.title });
    expect(
      screen.getByRole('checkbox', { name: m.mark_open({ title: stored.title }) }),
    ).toBeTruthy();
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
