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
 * Time UP-12 may take, shrinking included. Failing runs took 7.6 s to 30 s (measured 2026-12-07;
 * 30 s is this limit, reached while shrinking), past the Vitest default of 5 s, which then
 * reported only "timed out" (FR-010). At the limit fast-check stops and reports the seed and the
 * shortest input found so far; the Vitest timeout leaves it time to do so.
 */
const UP12_TIME_LIMIT_MS = 30_000;
const UP12_TEST_TIMEOUT_MS = 35_000;
/**
 * In a planted-bug check (`scripts/ui-planted-check.sh` sets `UI_PLANTED_CHECK=1`) only the
 * failure counts, so UP-12 stops at its first failure without shrinking (`endOnFailure`). With
 * shrinking, PB-7 took the check to 50 s (measured 2026-12-07, load average 0.9; SC-004 allows
 * 30 s). Normal runs shrink, as FR-010 requires.
 */
const UP12_END_ON_FAILURE = process.env.UI_PLANTED_CHECK === '1';

/** A response built when its request arrived; `deliver` hands it to the page and records it. */
interface Delivery {
  deliver: () => Response;
}

/**
 * In-memory stand-in for the API of one list: stores status changes on the current version only
 * (else `412 task-changed` with the current task) and appends added tasks (001 FR-005, FR-016 to
 * FR-018). It builds each response when the request arrives (a load holds the tasks as stored
 * then; a write is stored then). The test delays both the arrival and the delivery, so a load can
 * be answered before a write sent earlier and still reach the page after that write's response
 * (spec 003 FR-007, Edge Cases). Test double for UP-12 (research R7).
 */
class FakeListServer {
  readonly tasks: TaskDto[];
  /** The newest version of each task a delivered write response (change or addition) carried. */
  readonly newestDelivered = new Map<string, TaskDto>();
  private added = 0;

  /** `number` (1, 2, …) keeps the IDs of tasks added to different lists apart. */
  constructor(
    readonly list: ListDto,
    private readonly number: number,
  ) {
    this.tasks = list.tasks.map((task) => ({ ...task }));
  }

  /** A write response carrying `task`: recorded when it reaches the page. */
  private written(response: (task: TaskDto) => Response, task: TaskDto): Delivery {
    const sent = { ...task };
    return {
      deliver: () => {
        const newest = this.newestDelivered.get(sent.id);
        if (newest === undefined || sent.version > newest.version) {
          this.newestDelivered.set(sent.id, sent);
        }
        return response(sent);
      },
    };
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

  /** A copy of the stored tasks, as a load answers them now. */
  snapshot(): TaskDto[] {
    return this.tasks.map((task) => ({ ...task }));
  }

  /** Answers a write when it arrives: an addition or a status change. */
  async reply(request: Request): Promise<Delivery> {
    if (request.method === 'POST') {
      const { title } = (await request.json()) as { title: string };
      return this.written((task) => jsonResponse(HTTP_STATUS.created, task), this.store(title));
    }
    // Path `/lists/{listId}/tasks/{taskId}/status`.
    const taskId = /\/tasks\/([^/]+)\/status$/.exec(new URL(request.url).pathname)?.[1] ?? '';
    const task = this.tasks.find((stored) => stored.id === taskId);
    if (task === undefined) {
      const response = problemResponse('task-not-found', HTTP_STATUS.notFound);
      return { deliver: () => response };
    }
    const version = Number((request.headers.get('If-Match') ?? '').replaceAll('"', ''));
    const { status } = (await request.json()) as { status: TaskDto['status'] };
    if (version !== task.version) {
      return this.written(
        (currentTask) =>
          problemResponse('task-changed', HTTP_STATUS.preconditionFailed, { currentTask }),
        task,
      );
    }
    task.status = status;
    task.version += NEXT_VERSION;
    return this.written((stored) => jsonResponse(HTTP_STATUS.ok, stored), task);
  }
}

/** The fake servers of the generated lists, by list ID; any other list ID is not found. */
class FakeApi {
  readonly servers: Map<string, FakeListServer>;
  /** Loads the page requested, numbered in request order. */
  private loadsRequested = 0;
  /** What each load answered, by load number: its list and tasks as stored when it arrived. */
  private readonly loads = new Map<number, { listId: string; tasks: TaskDto[] }>();
  /** Loads whose response reached the page. */
  private readonly loadsDelivered = new Set<number>();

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

  /** Numbers a load when the page requests it. */
  requestLoad(): number {
    this.loadsRequested += 1;
    return this.loadsRequested;
  }

  /**
   * Answers a request when it arrives; `load` is the number of a load (0 for a write).
   * Path `/lists/{listId}`, `/lists/{listId}/tasks` or `/lists/{listId}/tasks/{taskId}/status`.
   */
  async reply(request: Request, load: number): Promise<Delivery> {
    const listId = /\/lists\/([^/]+)/.exec(new URL(request.url).pathname)?.[1] ?? '';
    const server = this.servers.get(listId);
    if (server === undefined) {
      const response = problemResponse('list-not-found', HTTP_STATUS.notFound);
      return { deliver: () => response };
    }
    if (request.method !== 'GET') return server.reply(request);
    const tasks = server.snapshot();
    this.loads.set(load, { listId, tasks });
    const response = jsonResponse(HTTP_STATUS.ok, { ...server.list, tasks });
    return {
      deliver: () => {
        this.loadsDelivered.add(load);
        return response;
      },
    };
  }

  /**
   * What the open list must show now (spec 003 FR-007): every task of the latest load or of a
   * delivered write response, at its newest version, by position; null while the latest load has
   * not reached the page. A load the page requested earlier is dropped (US3 #2), so its tasks do
   * not count. Another user's change shows only after a request.
   */
  expected(): TaskDto[] | null {
    const latest = this.loads.get(this.loadsRequested);
    if (latest === undefined || !this.loadsDelivered.has(this.loadsRequested)) return null;
    const server = this.servers.get(latest.listId);
    if (server === undefined || latest.listId !== page.params.listId) return null;
    const newest = new Map(latest.tasks.map((task) => [task.id, task]));
    for (const task of server.newestDelivered.values()) {
      const known = newest.get(task.id);
      if (known === undefined || task.version > known.version) newest.set(task.id, task);
    }
    return [...newest.values()].sort((a, b) => a.position - b.position);
  }
}

/** The page shows exactly `expected`: titles in order, and each checkbox's status. */
function expectTasksShown(container: HTMLElement, expected: TaskDto[]): void {
  const items = [...container.querySelectorAll('li.task')];
  expect(items.map((item) => item.querySelector('label')?.textContent)).toEqual(
    expected.map((task) => task.title),
  );
  expect(
    items.map((item) => item.querySelector<HTMLInputElement>('input[type="checkbox"]')?.checked),
  ).toEqual(expected.map((task) => task.status === 'done'));
}

/** Performs one generated action on the page; `step` runs one scheduler step. */
async function perform(
  action: ListAction,
  container: HTMLElement,
  api: FakeApi,
  s: fc.Scheduler,
  step: (run: () => Promise<void>) => Promise<void>,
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
      if (s.count() > 0) await s.waitOne(step);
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
            // US3 #3 starts from "a list page with tasks": the first load answers at once. Every later
            // request takes two scheduled steps: it arrives (the response is built), then it is
            // delivered.
            stubFetch((request) => {
              const load = request.method === 'GET' ? api.requestLoad() : 0;
              if (load === 1) return api.reply(request, load).then((built) => built.deliver());
              return s
                .schedule(Promise.resolve(request.method), `arrives ${request.url}`)
                .then(() => s.schedule(api.reply(request, load), `delivered ${request.url}`))
                .then((built) => built.deliver());
            });
            localStorage.clear();
            page.params.listId = lists[0].id;
            const { container } = render(ListPage);
            await settle();
            // FR-007 holds after every step, not only at the end: a wrong status that a later
            // response replaces is still a fault.
            const check = () => {
              const expected = api.expected();
              if (expected !== null) expectTasksShown(container, expected);
            };
            const step = async (run: () => Promise<void>) => {
              await act(run);
              check();
            };
            for (const action of actions) {
              await perform(action, container, api, s, step);
              check();
            }
            await s.waitIdle(step);
            const expected = api.expected();
            expect(expected).not.toBeNull();
            if (expected !== null) expectTasksShown(container, expected);
            cleanup();
          },
        ),
        {
          endOnFailure: UP12_END_ON_FAILURE,
          plugins: [fc.interruptAfterTimeLimit(UP12_TIME_LIMIT_MS, { failOnInterrupt: true })],
        },
      );
    },
    UP12_TEST_TIMEOUT_MS,
  );
});
