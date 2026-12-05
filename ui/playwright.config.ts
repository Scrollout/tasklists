import { defineConfig, devices } from '@playwright/test';
import { BASE_URL } from './e2e/helpers/config';

// Servers are not started here: `just e2e` runs `docker compose --profile test up -d --wait`.
export default defineConfig({
  testDir: './e2e',
  testMatch: '**/*.spec.ts',
  reporter: [['list'], ['html', { open: 'never' }]],
  use: { baseURL: BASE_URL, ...devices['Desktop Chrome'] },
  projects: [
    {
      name: 'main',
      testIgnore: /storage-failure\.spec\.ts/,
      fullyParallel: true,
    },
    {
      // Stops the database: runs after `main`, so no other test runs while it is down.
      name: 'storage-failure',
      testMatch: /storage-failure\.spec\.ts/,
      dependencies: ['main'],
      fullyParallel: false,
    },
  ],
});
