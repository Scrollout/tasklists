import { randomInt } from 'node:crypto';
import { test as base, expect, type BrowserContext, type Page } from '@playwright/test';

const OCTET_MIN = 1;
const OCTET_MAX_EXCLUSIVE = 255;
const PRIVATE_NETWORK_PREFIX = '10';

/** A random private address, so each caller gets its own rate-limit bucket. */
export function randomAddress(): string {
  const octet = () => randomInt(OCTET_MIN, OCTET_MAX_EXCLUSIVE);
  return [PRIVATE_NETWORK_PREFIX, octet(), octet(), octet()].join('.');
}

interface Fixtures {
  /** The `X-Forwarded-For` address of this test's own browser context and `request`. */
  forwardedFor: string;
  /** Opens a page for another user with their own network address. */
  newUserPage: () => Promise<Page>;
}

export const test = base.extend<Fixtures>({
  // eslint-disable-next-line no-empty-pattern -- Playwright requires destructuring here
  forwardedFor: async ({}, use) => {
    await use(randomAddress());
  },
  extraHTTPHeaders: async ({ forwardedFor }, use) => {
    await use({ 'X-Forwarded-For': forwardedFor });
  },
  newUserPage: async ({ browser, baseURL }, use) => {
    const contexts: BrowserContext[] = [];
    await use(async () => {
      const context = await browser.newContext({
        baseURL,
        extraHTTPHeaders: { 'X-Forwarded-For': randomAddress() },
      });
      contexts.push(context);
      return context.newPage();
    });
    await Promise.all(contexts.map((context) => context.close()));
  },
});

export { expect };
