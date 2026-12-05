import { defineConfig } from 'vitest/config';

// Repository-level checks (scripts, CI configuration, proofs): plain Node, no browser setup.
export default defineConfig({
  test: {
    environment: 'node',
    include: ['tests/repo/**/*.test.ts'],
  },
});
