import { sveltekit } from '@sveltejs/kit/vite';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [sveltekit(), svelteTesting()],
  test: {
    environment: 'jsdom',
    include: ['tests/**/*.test.ts'],
    exclude: ['tests/repo/**', 'tests/docs/**', 'node_modules/**'],
    setupFiles: ['tests/setup.ts'],
    // Used only with `--coverage` (`just sonar`); `npm test` does not measure coverage.
    coverage: {
      provider: 'v8',
      reporter: ['text-summary', 'lcov'],
      include: ['src/**/*.ts'],
      exclude: ['src/lib/generated/**', 'src/lib/paraglide/**'],
    },
  },
});
