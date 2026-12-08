import { defineConfig } from 'vitest/config';

// Architecture documentation checks (spec 006): run by `just docs-check` after the OKF validator
// and the graph view, never by `just repo-checks`. Plain Node, no browser setup.
export default defineConfig({
  test: {
    environment: 'node',
    include: ['tests/docs/**/*.test.ts'],
  },
});
