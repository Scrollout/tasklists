import fc from 'fast-check';
import { afterEach, beforeEach, vi } from 'vitest';
import { PROPERTY_SEED } from './arbitraries';
import { clearUnstubbedFetchCalls, installFetchGuard, unstubbedFetchCalls } from './helpers';

// One fixed seed for every generated-input test (constitution Principle III; spec 003 FR-009).
fc.configureGlobal({ seed: PROPERTY_SEED });

beforeEach(() => {
  installFetchGuard();
});

afterEach(() => {
  const calls = unstubbedFetchCalls();
  clearUnstubbedFetchCalls();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  if (calls.length > 0) {
    throw new Error(`fetch was called without a test stub (spec 003 FR-012): ${calls.join(', ')}`);
  }
});
