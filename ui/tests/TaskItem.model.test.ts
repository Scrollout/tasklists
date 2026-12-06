import fc from 'fast-check';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { Task } from '../src/lib/api/client';
import TaskItem from '../src/lib/components/TaskItem.svelte';
import { m } from '../src/lib/paraglide/messages.js';
import { HTTP_STATUS } from '../src/lib/problems';
import { aTaskArb, aTaskOutcomeArb, type TaskOutcome } from './arbitraries';
import { jsonResponse, problemResponse } from './builders';
import { settle, stubFetch } from './helpers';

/** Steps per generated sequence: enough for several changes, failures, and retries. */
const COMMANDS_MAX = 20;
/** Versions advance by one per stored change (001 research R4). */
const NEXT_VERSION = 1;

type Status = Task['status'];

interface Change {
  status: Status;
  version: number;
}

/** Model of one task row (data-model.md, Models: `TaskItem`), plus the key rule (001 FR-015). */
interface TaskModel {
  stored: Change;
  pending: Change | null;
  retry: Change | null;
  /** The notice text: empty, saving failed, changed by another user, or reload. */
  notice: string;
  /** The change whose key is still live (not yet stored), and that key. */
  keyChange: string | null;
  lastKey: string | null;
}

interface Request {
  change: Change;
  key: string;
  reply: (response: Response | Error) => void;
}

interface TaskReal {
  container: HTMLElement;
  task: () => Task;
  requests: Request[];
  open: Request[];
}

const opposite = (status: Status): Status => (status === 'open' ? 'done' : 'open');
const textOf = (change: Change) => `${change.status}@${change.version}`;

function expectMatches(model: TaskModel, real: TaskReal): void {
  const checkbox = real.container.querySelector<HTMLInputElement>('input[type="checkbox"]');
  expect(checkbox?.checked).toBe(model.stored.status === 'done');
  expect(real.task().version).toBe(model.stored.version);
  const retryButton = [...real.container.querySelectorAll('button')].some(
    (button) => button.textContent === m.try_again(),
  );
  expect(retryButton).toBe(model.retry !== null);
  expect(real.container.querySelector('.notice')?.textContent ?? '').toBe(model.notice);
  expect(real.open).toHaveLength(model.pending === null ? 0 : 1);
}

/** Checks the request a click or retry sent, then records it as pending. */
async function expectSent(model: TaskModel, real: TaskReal, change: Change, before: number) {
  await settle();
  expect(real.requests).toHaveLength(before + 1);
  const sent = real.requests[before];
  expect(sent.change).toEqual(change);
  const keysBefore = new Set(real.requests.slice(0, before).map((request) => request.key));
  // Same change while its key is live → same key; otherwise a key never sent before.
  if (model.keyChange === textOf(change)) expect(sent.key).toBe(model.lastKey);
  else expect(keysBefore.has(sent.key)).toBe(false);
  model.keyChange = textOf(change);
  model.lastKey = sent.key;
  model.pending = change;
  model.retry = null;
  model.notice = '';
}

/** `Click`: always generated, so clicking during a save is tried too; it must send nothing. */
class ClickCommand implements fc.AsyncCommand<TaskModel, TaskReal> {
  check = () => true;
  async run(model: TaskModel, real: TaskReal): Promise<void> {
    const before = real.requests.length;
    const checkbox = real.container.querySelector('input[type="checkbox"]');
    if (checkbox === null) throw new Error('no checkbox');
    await fireEvent.click(checkbox);
    if (model.pending === null) {
      const change = { status: opposite(model.stored.status), version: model.stored.version };
      await expectSent(model, real, change, before);
    } else {
      await settle();
      expect(real.requests).toHaveLength(before);
    }
    expectMatches(model, real);
  }
  toString = () => 'Click';
}

class RetryCommand implements fc.AsyncCommand<TaskModel, TaskReal> {
  check = (model: Readonly<TaskModel>) => model.retry !== null && model.pending === null;
  async run(model: TaskModel, real: TaskReal): Promise<void> {
    const before = real.requests.length;
    const button = [...real.container.querySelectorAll('button')].find(
      (candidate) => candidate.textContent === m.try_again(),
    );
    if (button === undefined || model.retry === null) throw new Error('no retry offered');
    await fireEvent.click(button);
    await expectSent(model, real, model.retry, before);
    expectMatches(model, real);
  }
  toString = () => 'Retry';
}

class SettleCommand implements fc.AsyncCommand<TaskModel, TaskReal> {
  constructor(readonly outcome: TaskOutcome) {}
  check = (model: Readonly<TaskModel>) => model.pending !== null;
  async run(model: TaskModel, real: TaskReal): Promise<void> {
    const request = real.open.shift();
    const { pending } = model;
    if (request === undefined || pending === null) throw new Error('no change in flight');
    const task = real.task();
    switch (this.outcome.kind) {
      case 'stored': {
        const stored = { status: pending.status, version: pending.version + NEXT_VERSION };
        request.reply(jsonResponse(HTTP_STATUS.ok, { ...task, ...stored }));
        model.stored = stored;
        model.keyChange = null;
        break;
      }
      case 'changed': {
        const current = {
          status: this.outcome.status,
          version: model.stored.version + this.outcome.versionsAhead,
        };
        request.reply(
          problemResponse('task-changed', HTTP_STATUS.preconditionFailed, {
            currentTask: { ...task, ...current },
          }),
        );
        model.stored = current;
        model.keyChange = null;
        model.notice = m.changed_by_another_user();
        break;
      }
      case 'changed-no-current':
        request.reply(problemResponse('task-changed', HTTP_STATUS.preconditionFailed));
        model.notice = m.task_changed_reload();
        break;
      case 'not-found':
        request.reply(problemResponse('task-not-found', HTTP_STATUS.notFound));
        model.notice = m.task_not_found();
        break;
      case 'failed':
        request.reply(
          this.outcome.lost
            ? new TypeError('Failed to fetch')
            : problemResponse('storage-unavailable', HTTP_STATUS.serviceUnavailable),
        );
        model.retry = pending;
        model.notice = m.status_saving_failed();
        break;
    }
    model.pending = null;
    await settle();
    expectMatches(model, real);
  }
  toString = () => `Settle(${JSON.stringify(this.outcome)})`;
}

describe('A task row shows only confirmed statuses and offers retry only when it can work (spec 003 US4 #4–7, FR-008)', () => {
  it('us4_04 any sequence of clicks, retries, and replies matches the task model', async () => {
    // The checks run inside the model commands; fail if none ran.
    expect.hasAssertions();
    await fc.assert(
      fc.asyncProperty(
        aTaskArb,
        fc.commands(
          [
            fc.constant(new ClickCommand()),
            fc.constant(new RetryCommand()),
            aTaskOutcomeArb.map((outcome) => new SettleCommand(outcome)),
          ],
          { maxCommands: COMMANDS_MAX },
        ),
        async (initial, commands) => {
          const requests: Request[] = [];
          const open: Request[] = [];
          stubFetch(async (request) => {
            const { status } = (await request.clone().json()) as { status: Status };
            const version = Number((request.headers.get('If-Match') ?? '').replaceAll('"', ''));
            return new Promise<Response>((resolve, reject) => {
              const entry: Request = {
                change: { status, version },
                key: request.headers.get('Idempotency-Key') ?? '',
                reply: (response) => {
                  if (response instanceof Error) reject(response);
                  else resolve(response);
                },
              };
              requests.push(entry);
              open.push(entry);
            });
          });
          let task = initial;
          const onChanged = (changed: Task) => {
            task = changed;
            void view.rerender({ task: changed, onChanged });
          };
          const view = render(TaskItem, { task, onChanged });
          try {
            await fc.asyncModelRun(
              () => ({
                model: {
                  stored: { status: initial.status, version: initial.version },
                  pending: null,
                  retry: null,
                  notice: '',
                  keyChange: null,
                  lastKey: null,
                },
                real: { container: view.container, task: () => task, requests, open },
              }),
              commands,
            );
          } finally {
            cleanup();
          }
        },
      ),
    );
  });
});
