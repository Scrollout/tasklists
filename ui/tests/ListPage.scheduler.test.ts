import fc from 'fast-check';
import { flushSync } from 'svelte';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { m } from '../src/lib/paraglide/messages.js';
import { HTTP_STATUS } from '../src/lib/problems';
import ListPage from '../src/routes/lists/[listId]/+page.svelte';
import {
  aListActionsArb,
  aListArb,
  aListLoadsArb,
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
const HEX = 16;

/**
 * In-memory stand-in for the API of one list: stores status changes on the current version only
 * (else `412 task-changed` with the current task) and appends added tasks (001 FR-005, FR-016 to
 * FR-018). Test double for UP-12 (research R7).
 */
class FakeListServer {
  readonly tasks: TaskDto[];
  /**
   * The status of each task as last sent to this page. Another user's change reaches the page
   * only with the page's next request for that task (001 FR-018), so this is what it must show.
   */
  readonly sentStatus = new Map<string, TaskDto['status']>();
  private added = 0;

  constructor(readonly list: ListDto) {
    this.tasks = list.tasks.map((task) => ({ ...task }));
  }

  private sent(task: TaskDto): TaskDto {
    this.sentStatus.set(task.id, task.status);
    return { ...task };
  }

  /** Another user changes the task at `index` (counted over the stored tasks). */
  otherUserToggles(index: number): void {
    if (this.tasks.length === 0) return;
    const task = this.tasks[index % this.tasks.length];
    task.status = task.status === 'open' ? 'done' : 'open';
    task.version += NEXT_VERSION;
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
      this.added += 1;
      // A UUID no generated list uses: the fake server's own numbering (version nibble f).
      const id = `ffffffff-ffff-ffff-bfff-${this.added.toString(HEX).padStart(UUID_TAIL_DIGITS, '0')}`;
      const task: TaskDto = {
        id,
        listId: this.list.id,
        title,
        position: this.tasks.length + 1,
        status: 'open',
        version: 1,
      };
      this.tasks.push(task);
      return jsonResponse(HTTP_STATUS.created, this.sent(task));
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

/** Performs one generated action on the page. */
async function perform(
  action: ListAction,
  container: HTMLElement,
  server: FakeListServer,
  s: fc.Scheduler,
): Promise<void> {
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
    case 'add': {
      const input = container.querySelector<HTMLInputElement>('form input[type="text"]');
      const form = container.querySelector('form');
      if (input === null || form === null) return;
      await fireEvent.input(input, { target: { value: action.title } });
      await fireEvent.submit(form);
      break;
    }
    case 'release':
      if (s.count() > 0) await s.waitOne(act);
      return;
  }
  flushSync();
}

describe('Late responses never lose a task (spec 003 US3 #3, FR-007)', () => {
  it('us3_03 every stored task shows once, in stored order, with the last status the page received', async () => {
    await fc.assert(
      fc.asyncProperty(fc.scheduler(), aListArb, aListActionsArb, async (s, list, actions) => {
        const server = new FakeListServer(list);
        stubFetch((request) =>
          request.method === 'GET'
            ? server.reply(request)
            : s
                .schedule(Promise.resolve(request.method), request.url)
                .then(() => server.reply(request)),
        );
        localStorage.clear();
        page.params.listId = list.id;
        const { container } = render(ListPage);
        await settle();
        for (const action of actions) await perform(action, container, server, s);
        await s.waitIdle(act);

        const items = [...container.querySelectorAll('li.task')];
        const stored = [...server.tasks].sort((a, b) => a.position - b.position);
        expect(items.map((item) => item.querySelector('label')?.textContent)).toEqual(
          stored.map((task) => task.title),
        );
        expect(
          items.map(
            (item) => item.querySelector<HTMLInputElement>('input[type="checkbox"]')?.checked,
          ),
        ).toEqual(stored.map((task) => server.sentStatus.get(task.id) === 'done'));
        cleanup();
      }),
    );
  });
});
