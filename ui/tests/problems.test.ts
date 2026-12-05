import { describe, expect, it } from 'vitest';
import { PROBLEM_TYPE_URIS } from '../src/lib/generated/problems';
import { slugOf } from '../src/lib/problems';

const GENERIC_TYPE = 'about:blank';

describe('slugOf', () => {
  it('knows every problem type the contract documents', () => {
    const contractTypes = PROBLEM_TYPE_URIS.filter((uri) => uri !== GENERIC_TYPE);
    expect(contractTypes.length).toBeGreaterThan(0);
    for (const uri of contractTypes) expect(slugOf(uri)).not.toBe('unknown');
  });

  it('treats generic and foreign types as unknown', () => {
    expect(slugOf(GENERIC_TYPE)).toBe('unknown');
    expect(slugOf(`${PROBLEM_TYPE_URIS[0]}-not-in-contract`)).toBe('unknown');
    expect(slugOf(undefined)).toBe('unknown');
  });
});
