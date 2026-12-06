import fc from 'fast-check';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { flushSync } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import type { ApiResult } from '../src/lib/api/client';
import TitleForm from '../src/lib/components/TitleForm.svelte';
import { TASK_TITLE_MAX_GRAPHEMES } from '../src/lib/generated/limits';
import { HTTP_STATUS } from '../src/lib/problems';
import { aFormOutcomeArb, aTitleTextArb, type FormOutcome } from './arbitraries';
import { settle } from './helpers';

/** Steps per generated sequence: enough for several overlapping saves. */
const COMMANDS_MAX = 20;
const LABEL = 'Title';
const BUTTON = 'Save';

/** Model of the form (data-model.md, Models: `TitleForm`). */
interface FormModel {
  text: string;
  inFlight: string | null;
  failedText: string | null;
  lastKey: string | null;
}

interface Sent {
  title: string;
  key: string;
  reply: (result: ApiResult<unknown>) => void;
}

interface FormReal {
  input: HTMLInputElement;
  button: HTMLButtonElement;
  form: HTMLFormElement;
  sent: Sent[];
  /** Replies not yet settled; at most one save is in flight (001 FR-015). */
  open: Sent[];
  onSuccess: ReturnType<typeof vi.fn>;
}

function resultOf(outcome: Exclude<FormOutcome, 'saved'>): ApiResult<unknown> {
  switch (outcome) {
    case 'rejected':
      return {
        kind: 'problem',
        problem: {
          slug: 'validation-failed',
          status: HTTP_STATUS.unprocessable,
          title: 'validation-failed',
          errors: [{ field: 'title', code: 'required' }],
        },
      };
    case 'failed':
      return {
        kind: 'problem',
        problem: {
          slug: 'storage-unavailable',
          status: HTTP_STATUS.serviceUnavailable,
          title: 'storage-unavailable',
          errors: [],
        },
      };
    case 'lost':
      return { kind: 'network' };
  }
}

/** The checks of the model after every step. */
function expectMatches(model: FormModel, real: FormReal): void {
  expect(real.input.value).toBe(model.text);
  expect(real.button.disabled).toBe(model.inFlight !== null);
  expect(real.open).toHaveLength(model.inFlight === null ? 0 : 1);
}

class TypeCommand implements fc.AsyncCommand<FormModel, FormReal> {
  constructor(readonly text: string) {}
  check = () => true;
  async run(model: FormModel, real: FormReal): Promise<void> {
    await fireEvent.input(real.input, { target: { value: this.text } });
    flushSync();
    model.text = this.text;
    expectMatches(model, real);
  }
  toString = () => `Type(${JSON.stringify(this.text)})`;
}

/** `Submit`: always generated, so submitting during a save is tried too; it must send nothing. */
class SubmitCommand implements fc.AsyncCommand<FormModel, FormReal> {
  check = () => true;
  async run(model: FormModel, real: FormReal): Promise<void> {
    const before = real.sent.length;
    const keysBefore = new Set(real.sent.map((sent) => sent.key));
    await fireEvent.submit(real.form);
    flushSync();
    if (model.inFlight !== null) {
      expect(real.sent).toHaveLength(before);
    } else {
      expect(real.sent).toHaveLength(before + 1);
      const { title, key } = real.sent[before];
      expect(title).toBe(model.text);
      // Same text after a failure → same key; otherwise a key never sent before (001 FR-015).
      if (model.failedText === model.text) expect(key).toBe(model.lastKey);
      else expect(keysBefore.has(key)).toBe(false);
      model.inFlight = model.text;
      model.lastKey = key;
    }
    expectMatches(model, real);
  }
  toString = () => 'Submit';
}

class SettleCommand implements fc.AsyncCommand<FormModel, FormReal> {
  constructor(readonly outcome: FormOutcome) {}
  check = (model: Readonly<FormModel>) => model.inFlight !== null;
  async run(model: FormModel, real: FormReal): Promise<void> {
    const sent = real.open.shift();
    if (sent === undefined) throw new Error('no save in flight');
    const successes = real.onSuccess.mock.calls.length;
    const data = { title: sent.title };
    sent.reply(this.outcome === 'saved' ? { kind: 'ok', data } : resultOf(this.outcome));
    await settle();
    if (this.outcome === 'saved') {
      model.failedText = null;
      if (model.text === model.inFlight) model.text = '';
      expect(real.onSuccess.mock.calls).toHaveLength(successes + 1);
    } else {
      model.failedText = model.inFlight;
      expect(real.onSuccess.mock.calls).toHaveLength(successes);
    }
    model.inFlight = null;
    expectMatches(model, real);
  }
  toString = () => `Settle(${this.outcome})`;
}

describe('Title forms keep one save and the right key (spec 003 US4 #1–3, FR-008)', () => {
  it('us4_01 any sequence of typing, submitting, and replies matches the form model', async () => {
    // The checks run inside the model commands; fail if none ran.
    expect.hasAssertions();
    await fc.assert(
      fc.asyncProperty(
        fc.commands(
          [
            aTitleTextArb.map((text) => new TypeCommand(text)),
            fc.constant(new SubmitCommand()),
            aFormOutcomeArb.map((outcome) => new SettleCommand(outcome)),
          ],
          { maxCommands: COMMANDS_MAX },
        ),
        async (commands) => {
          const sent: Sent[] = [];
          const open: Sent[] = [];
          const onSuccess = vi.fn();
          const send = (title: string, key: string) =>
            new Promise<ApiResult<unknown>>((reply) => {
              const entry = { title, key, reply };
              sent.push(entry);
              open.push(entry);
            });
          const { container } = render(TitleForm, {
            label: LABEL,
            buttonLabel: BUTTON,
            max: TASK_TITLE_MAX_GRAPHEMES,
            send,
            onSuccess,
          });
          const input = container.querySelector('input');
          const button = container.querySelector('button');
          const form = container.querySelector('form');
          if (input === null || button === null || form === null) throw new Error('no form');
          try {
            await fc.asyncModelRun(
              () => ({
                model: { text: '', inFlight: null, failedText: null, lastKey: null },
                real: { input, button, form, sent, open, onSuccess },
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
