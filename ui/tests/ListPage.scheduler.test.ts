import fc from 'fast-check';
import { flushSync } from 'svelte';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { m } from '../src/lib/paraglide/messages.js';
import { HTTP_STATUS } from '../src/lib/problems';
import ListPage from '../src/routes/lists/[listId]/+page.svelte';
import {
  aListActionsArb,
  aListLoadsArb,
  aTwoListsArb,
  type ListAction,
  type LoadOutcome,
} from './arbitraries';
import { jsonResponse, problemResponse, type ListDto, type TaskDto } from './builders';
import { settle, stubFetch } from './helpers';
import { page } from './pageState.svelte';

vi.mock('$app/state', async () => import('./pageState.svelte'));

/** Runs one scheduler step, then lets the page react to it. */
async function act(step: () => Promise<void>): Promise<void> {
  await step();
  await settle();
}

function responseFor(outcome: LoadOutcome): Promise<Response> {
  switch (outcome.kind) {
    case 'ok':
      return Promise.resolve(jsonResponse(HTTP_STATUS.ok, outcome.list));
    case 'not-found':
      return Promise.resolve(problemResponse('list-not-found', HTTP_STATUS.notFound));
    case 'malformed':
      return Promise.resolve(problemResponse('malformed-request', HTTP_STATUS.badRequest));
    case 'failed':
      return Promise.resolve(new Response(null, { status: outcome.status }));
    case 'network':
      return Promise.reject(new TypeError('Failed to fetch'));
  }
}

/** What the page must show for an outcome: the `h1` text, or no `h1` and the failure notice. */
function expectShows(container: HTMLElement, outcome: LoadOutcome): void {
  const heading = container.querySelector('h1')?.textContent ?? null;
  switch (outcome.kind) {
    case 'ok':
      expect(heading).toBe(outcome.list.title);
      break;
    case 'not-found':
    case 'malformed':
      expect(heading).toBe(m.list_not_found());
      break;
    case 'failed':
    case 'network':
      expect(heading).toBeNull();
      expect(container.textContent).toContain(m.loading_failed());
      break;
  }
}

beforeEach(() => localStorage.clear());
afterEach(() => cleanup());

describe('Late responses never show the wrong list (spec 003 US3, FR-007)', () => {
  it('us3_01 the page shows the outcome of the list opened last, for any order of responses', async () => {
    await fc.assert(
      fc.asyncProperty(fc.scheduler(), aListLoadsArb, async (s, loads) => {
        const outcomes = new Map(loads.map(({ id, outcome }) => [id, outcome]));
        stubFetch((request) => {
          const id = new URL(request.url).pathname.split('/').pop() ?? '';
          const outcome = outcomes.get(id);
          if (outcome === undefined) throw new Error(`unexpected request ${request.url}`);
          // The reply is built once the scheduler releases it, so a network failure rejects
          // only when it reaches the page.
          return s.schedule(Promise.resolve(id), id).then(() => responseFor(outcome));
        });
        localStorage.clear();
        const [first, ...later] = loads;
        page.params.listId = first.id;
        const { container } = render(ListPage);
        flushSync();
        for (const { id, arrivesEarly } of later) {
          // Some responses arrive before the user opens the next list.
          if (arrivesEarly && s.count() > 0) await s.waitOne(act);
          page.params.listId = id;
          flushSync();
        }
        await s.waitIdle(act);
        expectShows(container, loads[loads.length - 1].outcome);
        cleanup();
      }),
    );
  });
});

/** Versions advance by one per stored change (001 research R4). */
const NEXT_VERSION = 1;
/** Hex digits of the last UUID group, used to number the tasks the fake server adds. */
const UUID_TAIL_DIGITS = 12;
/** A list ID no generated list uses (version nibble f): "leave the list" in a reload. */
const OTHER_LIST_ID = 'ffffffff-ffff-ffff-bfff-ffffffffffff';
const HEX = 16;
/**
 * Time UP-12 may take, shrinking included. A failing run shrank for 7.6 s and 12.8 s (measured
 * 2026-12-07), past the Vitest default of 5 s, which then reported only "timed out" (FR-010). At
 * the limit fast-check stops and reports the seed and the shortest input found so far; the Vitest
 * timeout leaves it time to do so.
 */
const UP12_TIME_LIMIT_MS = 30_000;
const UP12_TEST_TIMEOUT_MS = 35_000;

/**
 * In-memory stand-in for the API of one list: stores status changes on the current version only
 * (else `412 task-changed` with the current task) and appends added tasks (001 FR-005, FR-016 to
 * FR-018). It stores a write when the request arrives; the test delays only the response, so an
 * older response can reach the page after a newer one (spec 003 FR-007). Test double for UP-12
 * (research R7).
 */
class FakeListServer {
  readonly tasks: TaskDto[];
  /**
   * The newest version of each task sent to this page. Another user's change reaches the page
   * only with the page's next request (001 FR-018), and an older response never replaces a newer
   * one (spec 003 FR-007), so this is what the page must show.
   */
  readonly newestSent = new Map<string, TaskDto>();
  private added = 0;

  /** `number` (1, 2, …) keeps the IDs of tasks added to different lists apart. */
  constructor(
    readonly list: ListDto,
    private readonly number: number,
  ) {
    this.tasks = list.tasks.map((task) => ({ ...task }));
  }

  private sent(task: TaskDto): TaskDto {
    const shown = this.newestSent.get(task.id);
    if (shown === undefined || task.version > shown.version)
      this.newestSent.set(task.id, { ...task });
    return { ...task };
  }

  /** Another user changes the task at `index` (counted over the stored tasks). */
  otherUserToggles(index: number): void {
    if (this.tasks.length === 0) return;
    const task = this.tasks[index % this.tasks.length];
    task.status = task.status === 'open' ? 'done' : 'open';
    task.version += NEXT_VERSION;
  }

  /** Another user adds a task: stored, but sent to this page only with its next load. */
  otherUserAdds(title: string): void {
    this.store(title);
  }

  private store(title: string): TaskDto {
    this.added += 1;
    // A UUID no generated list uses (version nibble f): server number, then its own count.
    const count = this.added.toString(HEX).padStart(UUID_TAIL_DIGITS - 1, '0');
    const id = `ffffffff-ffff-ffff-bfff-${this.number.toString(HEX)}${count}`;
    const task: TaskDto = {
      id,
      listId: this.list.id,
      title,
      position: this.tasks.length + 1,
      status: 'open',
      version: 1,
    };
    this.tasks.push(task);
    return task;
  }

  async reply(request: Request): Promise<Response> {
    if (request.method === 'GET') {
      return jsonResponse(HTTP_STATUS.ok, {
        ...this.list,
        tasks: this.tasks.map((task) => this.sent(task)),
      });
    }
    if (request.method === 'POST') {
      const { title } = (await request.json()) as { title: string };
      return jsonResponse(HTTP_STATUS.created, this.sent(this.store(title)));
    }
    // Path `/lists/{listId}/tasks/{taskId}/status`.
    const taskId = /\/tasks\/([^/]+)\/status$/.exec(new URL(request.url).pathname)?.[1] ?? '';
    const task = this.tasks.find((stored) => stored.id === taskId);
    if (task === undefined) return problemResponse('task-not-found', HTTP_STATUS.notFound);
    const version = Number((request.headers.get('If-Match') ?? '').replaceAll('"', ''));
    const { status } = (await request.json()) as { status: TaskDto['status'] };
    if (version !== task.version) {
      return problemResponse('task-changed', HTTP_STATUS.preconditionFailed, {
        currentTask: this.sent(task),
      });
    }
    task.status = status;
    task.version += NEXT_VERSION;
    return jsonResponse(HTTP_STATUS.ok, this.sent(task));
  }
}

/** The fake servers of the generated lists, by list ID; any other list ID is not found. */
class FakeApi {
  readonly servers: Map<string, FakeListServer>;

  constructor(lists: ListDto[]) {
    this.servers = new Map(
      lists.map((list, index) => [list.id, new FakeListServer(list, index + 1)]),
    );
  }

  /** The server of the list the page has open. */
  get open(): FakeListServer {
    const server = this.servers.get(page.params.listId ?? '');
    if (server === undefined) throw new Error(`no list open: ${page.params.listId}`);
    return server;
  }

  // Path `/lists/{listId}`, `/lists/{listId}/tasks` or `/lists/{listId}/tasks/{taskId}/status`.
  reply(request: Request): Promise<Response> {
    const listId = /\/lists\/([^/]+)/.exec(new URL(request.url).pathname)?.[1] ?? '';
    const server = this.servers.get(listId);
    if (server === undefined) {
      return Promise.resolve(problemResponse('list-not-found', HTTP_STATUS.notFound));
    }
    return server.reply(request);
  }
}

/** Performs one generated action on the page. */
async function perform(
  action: ListAction,
  container: HTMLElement,
  api: FakeApi,
  s: fc.Scheduler,
): Promise<void> {
  const server = api.open;
  switch (action.kind) {
    case 'toggle': {
      const boxes = container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
      if (boxes.length === 0) return;
      await fireEvent.click(boxes[action.index % boxes.length]);
      break;
    }
    case 'other-user-toggle':
      server.otherUserToggles(action.index);
      return;
    case 'other-user-add':
      server.otherUserAdds(action.title);
      return;
    case 'add': {
      const input = container.querySelector<HTMLInputElement>('form input[type="text"]');
      const form = container.querySelector('form');
      if (input === null || form === null) return;
      await fireEvent.input(input, { target: { value: action.title } });
      await fireEvent.submit(form);
      break;
    }
    case 'reload':
      // Leave the list and open it again: the page loads the stored tasks once more.
      page.params.listId = OTHER_LIST_ID;
      flushSync();
      await settle();
      page.params.listId = server.list.id;
      flushSync();
      await settle();
      return;
    case 'open-other-list':
      page.params.listId = [...api.servers.keys()].find((id) => id !== server.list.id) ?? '';
      flushSync();
      await settle();
      return;
    case 'release':
      if (s.count() > 0) await s.waitOne(act);
      return;
  }
  flushSync();
}

describe('Late responses never lose a task or show one of another list (spec 003 US3, FR-007)', () => {
  it(
    'us3_03 every task returned to the page shows once, in stored order, with the status of the newest version System returned',
    async () => {
      await fc.assert(
        fc.asyncProperty(
          fc.scheduler(),
          aTwoListsArb,
          aListActionsArb,
          async (s, lists, actions) => {
            const api = new FakeApi(lists);
            // Loads answer at once; a write is stored on arrival and only its response is delayed.
            stubFetch((request) =>
              request.method === 'GET'
                ? api.reply(request)
                : s.schedule(api.reply(request), request.url),
            );
            localStorage.clear();
            page.params.listId = lists[0].id;
            const { container } = render(ListPage);
            await settle();
            for (const action of actions) await perform(action, container, api, s);
            await s.waitIdle(act);

            const items = [...container.querySelectorAll('li.task')];
            // Only tasks of the list open now: a late response of the other list must not show.
            const returned = [...api.open.newestSent.values()].sort(
              (a, b) => a.position - b.position,
            );
            expect(items.map((item) => item.querySelector('label')?.textContent)).toEqual(
              returned.map((task) => task.title),
            );
            expect(
              items.map(
                (item) => item.querySelector<HTMLInputElement>('input[type="checkbox"]')?.checked,
              ),
            ).toEqual(returned.map((task) => task.status === 'done'));
            cleanup();
          },
        ),
        { plugins: [fc.interruptAfterTimeLimit(UP12_TIME_LIMIT_MS, { failOnInterrupt: true })] },
      );
    },
    UP12_TEST_TIMEOUT_MS,
  );
});
