import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { expect } from '@playwright/test';
import { BASE_URL } from './config';

const REPO_ROOT = resolve(import.meta.dirname, '../../..');
const COMPOSE_FILE = resolve(REPO_ROOT, 'compose.yaml');
const READY_STATUS = 200;
const READY_TIMEOUT_MS = 60_000;
const READY_POLL_INTERVAL_MS = 250;
const NO_RESPONSE = 0;

function compose(...args: string[]): void {
  execFileSync('docker', ['compose', '-f', COMPOSE_FILE, ...args], { stdio: 'inherit' });
}

export function stopDatabase(): void {
  compose('stop', 'db');
}

/** Starts the database and waits until `/health/ready` answers 200. */
export async function startDatabase(): Promise<void> {
  compose('start', 'db');
  await expect
    .poll(
      async () => {
        try {
          return (await fetch(`${BASE_URL}/health/ready`)).status;
        } catch {
          return NO_RESPONSE;
        }
      },
      { timeout: READY_TIMEOUT_MS, intervals: [READY_POLL_INTERVAL_MS] },
    )
    .toBe(READY_STATUS);
}
