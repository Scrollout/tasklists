import { afterEach, describe, expect, it, vi } from 'vitest';
import { Submission, generateUuid } from '../src/lib/submission';
import { aTaskTitle } from './builders';

const UUID_V4 = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

function counterKeys() {
  let next = 0;
  return () => `key-${(next += 1)}`;
}

describe('Submission', () => {
  it('uses a new key for new text', () => {
    const submission = new Submission(counterKeys());
    expect(submission.keyFor(aTaskTitle())).not.toBe(submission.keyFor(aTaskTitle()));
  });

  it('reuses the key for unchanged text after a failure or lost response', () => {
    const submission = new Submission(counterKeys());
    const text = aTaskTitle();
    const first = submission.keyFor(text);
    expect(submission.keyFor(text)).toBe(first);
    expect(submission.keyFor(text)).toBe(first);
  });

  it('uses a new key when the text changes after a failure', () => {
    const submission = new Submission(counterKeys());
    const first = submission.keyFor(aTaskTitle());
    expect(submission.keyFor(aTaskTitle())).not.toBe(first);
  });

  it('uses a new key after success, even for the same text', () => {
    const submission = new Submission(counterKeys());
    const text = aTaskTitle();
    const first = submission.keyFor(text);
    submission.succeeded();
    expect(submission.keyFor(text)).not.toBe(first);
  });
});

describe('generateUuid', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('returns a v4 UUID', () => {
    expect(generateUuid()).toMatch(UUID_V4);
  });

  it('builds a v4 UUID when crypto.randomUUID is missing (non-secure context)', () => {
    vi.stubGlobal('crypto', { getRandomValues: crypto.getRandomValues.bind(crypto) });
    const first = generateUuid();
    expect(first).toMatch(UUID_V4);
    expect(generateUuid()).not.toBe(first);
  });
});
