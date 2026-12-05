// Pseudo-locale run (constitution Principle IX, research R9): every page and state with
// `?lang=en-XA` shows only catalog text, which the pseudo-locale wraps in brackets. Error states
// come from `page.route` with the matching problem JSON, never from stopping the database.
// Runs only in `just e2e-pseudo` (E2E_LANG=en-XA); `just e2e` skips it.
import { randomUUID } from 'node:crypto';
import type { Page, Route } from '@playwright/test';
import { HTTP_STATUS, type ProblemSlug } from '../src/lib/problems';
import { expectNoA11yViolations } from './helpers/a11y';
import { addTaskViaApi, createListViaApi } from './helpers/api';
import { LIMITS, aListTitle, aTaskTitle, rememberedLists } from './helpers/builders';
import { expect, test } from './helpers/fixtures';
import { fulfillProblem, titleError } from './helpers/problems';
import {
  addTaskButton,
  createListButton,
  goHome,
  isPseudoLocaleRun,
  listTitleInput,
  m,
  openList,
  seedYourLists,
  taskCheckbox,
  taskTitleInput,
  withLang,
  yourLists,
} from './helpers/ui';

test.skip(!isPseudoLocaleRun, 'runs only in `just e2e-pseudo`');

/** Seconds in the `retryAfterSeconds` of a mocked `429`. */
const WAIT_SECONDS = 7;
/** Entries in a seeded "Your lists". */
const REMEMBERED = 3;

const CREATE_LIST = '**/api/v1/lists';
const LIST = '**/api/v1/lists/*';
const ADD_TASK = '**/api/v1/lists/*/tasks';
const SET_STATUS = '**/api/v1/lists/*/tasks/*/status';

/**
 * Visible text, and user-facing attributes, that is neither bracketed pseudo-locale text nor one
 * of `userTexts` (titles the user entered, which are data, not messages).
 */
function untranslated(page: Page, userTexts: string[]): Promise<string[]> {
  return page.evaluate((allowed) => {
    const ATTRIBUTES = ['aria-label', 'placeholder', 'title', 'alt'];
    const isPseudo = (text: string) => text.startsWith('[') && text.endsWith(']');
    const found: string[] = [];
    for (const element of document.body.querySelectorAll('*')) {
      if (!element.checkVisibility()) continue;
      const own = [...element.childNodes]
        .filter((node) => node.nodeType === Node.TEXT_NODE)
        .map((node) => node.textContent ?? '')
        .join('')
        .trim();
      if (own !== '' && !isPseudo(own) && !allowed.includes(own)) found.push(own);
      for (const name of ATTRIBUTES) {
        const value = element.getAttribute(name)?.trim();
        if (value !== undefined && value !== '' && !isPseudo(value)) found.push(`${name}=${value}`);
      }
    }
    return found;
  }, userTexts);
}

/** Fails on any untranslated text in the current state, then runs the axe-core check. */
async function expectOnlyCatalogText(page: Page, userTexts: string[] = []): Promise<void> {
  await expect(page).toHaveTitle(new RegExp(escapeRegExp(m.app_name())));
  expect(await untranslated(page, userTexts)).toEqual([]);
  await expectNoA11yViolations(page);
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** A route handler that answers only `method` with the problem; other methods pass through. */
function problemFor(method: string, slug: ProblemSlug, status: number, extra = {}) {
  return (route: Route) =>
    route.request().method() === method
      ? fulfillProblem(route, slug, status, extra)
      : route.continue();
}

/** Write failures shared by the create-list and add-task forms, with the message each shows. */
function titleFormFailures(max: number) {
  return [
    {
      slug: 'validation-failed' as const,
      status: HTTP_STATUS.unprocessable,
      extra: titleError('required'),
      message: m.title_required(),
    },
    {
      slug: 'validation-failed' as const,
      status: HTTP_STATUS.unprocessable,
      extra: titleError('too-long', max),
      message: m.title_too_long({ max }),
    },
    {
      slug: 'validation-failed' as const,
      status: HTTP_STATUS.unprocessable,
      extra: titleError('invalid-character'),
      message: m.title_invalid_character(),
    },
    {
      slug: 'rate-limited' as const,
      status: HTTP_STATUS.tooManyRequests,
      extra: { retryAfterSeconds: WAIT_SECONDS },
      message: m.too_many_requests({ seconds: WAIT_SECONDS }),
    },
    {
      slug: 'storage-unavailable' as const,
      status: HTTP_STATUS.serviceUnavailable,
      extra: {},
      message: m.saving_failed(),
    },
    {
      slug: 'malformed-request' as const,
      status: HTTP_STATUS.badRequest,
      extra: {},
      message: m.request_rejected(),
    },
  ];
}

test('pseudo_home_page', async ({ page }) => {
  await goHome(page);
  await expect(page.getByRole('heading', { level: 1, name: m.home_heading() })).toBeVisible();
  await expectOnlyCatalogText(page);
});

test('pseudo_home_page_with_your_lists', async ({ page }) => {
  const entries = rememberedLists(REMEMBERED);
  await goHome(page);
  await seedYourLists(page, entries);
  await page.goto(withLang('/'));
  await expect(yourLists(page)).toBeVisible();
  await expectOnlyCatalogText(
    page,
    entries.map((entry) => entry.title),
  );
});

test('pseudo_create_list_saving_and_failures', async ({ page }) => {
  await goHome(page);
  let release: () => void = () => undefined;
  await page.route(CREATE_LIST, async (route) => {
    await new Promise<void>((resolve) => (release = resolve));
    await fulfillProblem(route, 'storage-unavailable', HTTP_STATUS.serviceUnavailable);
  });
  await listTitleInput(page).fill(aListTitle());
  await createListButton(page).click();
  await expect(page.getByRole('button', { name: m.saving() })).toBeVisible();
  await expectOnlyCatalogText(page);
  release();
  await expect(page.getByText(m.saving_failed())).toBeVisible();
  await page.unroute(CREATE_LIST);

  for (const failure of titleFormFailures(LIMITS.listTitle)) {
    await page.route(CREATE_LIST, problemFor('POST', failure.slug, failure.status, failure.extra));
    await listTitleInput(page).fill(aListTitle());
    await createListButton(page).click();
    await expect(page.getByText(failure.message)).toBeVisible();
    await expectOnlyCatalogText(page);
    await page.unroute(CREATE_LIST);
  }
});

test('pseudo_list_page_loading_loaded_and_done', async ({ page, request }) => {
  const list = await createListViaApi(request);
  const task = await addTaskViaApi(request, list.id);
  const userTexts = [list.title, task.title];

  let release: () => void = () => undefined;
  await page.route(LIST, async (route) => {
    await new Promise<void>((resolve) => (release = resolve));
    await route.continue();
  });
  await openList(page, list.id);
  await expect(page.getByText(m.loading())).toBeVisible();
  await expectOnlyCatalogText(page);
  release();
  await expect(page.getByRole('heading', { level: 1, name: list.title })).toBeVisible();
  await page.unroute(LIST);
  await expectOnlyCatalogText(page, userTexts);

  await taskCheckbox(page, task.title).click();
  await expect(page.getByText(m.status_done(), { exact: true })).toBeVisible();
  await expectOnlyCatalogText(page, userTexts);
});

test('pseudo_empty_list', async ({ page, request }) => {
  const list = await createListViaApi(request);
  await openList(page, list.id);
  await expect(page.getByText(m.empty_list())).toBeVisible();
  await expectOnlyCatalogText(page, [list.title]);
});

test('pseudo_list_not_found', async ({ page }) => {
  await openList(page, randomUUID());
  await expect(page.getByRole('heading', { level: 1, name: m.list_not_found() })).toBeVisible();
  await expectOnlyCatalogText(page);
});

test('pseudo_list_loading_failed', async ({ page }) => {
  await page.route(LIST, problemFor('GET', 'storage-unavailable', HTTP_STATUS.serviceUnavailable));
  await openList(page, randomUUID());
  await expect(page.getByText(m.loading_failed())).toBeVisible();
  await expect(page.getByRole('button', { name: m.try_again() })).toBeVisible();
  await expectOnlyCatalogText(page);
});

test('pseudo_add_task_failures', async ({ page, request }) => {
  const list = await createListViaApi(request);
  await openList(page, list.id);
  await expect(page.getByText(m.empty_list())).toBeVisible();

  const failures = [
    ...titleFormFailures(LIMITS.taskTitle),
    {
      slug: 'list-full' as const,
      status: HTTP_STATUS.conflict,
      extra: {},
      message: m.list_full({ max: LIMITS.maxTasks }),
    },
  ];
  for (const failure of failures) {
    await page.route(ADD_TASK, problemFor('POST', failure.slug, failure.status, failure.extra));
    await taskTitleInput(page).fill(aTaskTitle());
    await addTaskButton(page).click();
    await expect(page.getByText(failure.message)).toBeVisible();
    await expectOnlyCatalogText(page, [list.title]);
    await page.unroute(ADD_TASK);
  }
});

test('pseudo_status_change_failures_and_conflict', async ({ page, request }) => {
  const list = await createListViaApi(request);
  const task = await addTaskViaApi(request, list.id);
  const userTexts = [list.title, task.title];
  await openList(page, list.id);
  await expect(taskCheckbox(page, task.title)).toBeVisible();

  const failures = [
    {
      slug: 'storage-unavailable' as const,
      status: HTTP_STATUS.serviceUnavailable,
      extra: {},
      message: m.status_saving_failed(),
    },
    {
      slug: 'rate-limited' as const,
      status: HTTP_STATUS.tooManyRequests,
      extra: { retryAfterSeconds: WAIT_SECONDS },
      message: m.too_many_requests({ seconds: WAIT_SECONDS }),
    },
    {
      slug: 'task-not-found' as const,
      status: HTTP_STATUS.notFound,
      extra: {},
      message: m.task_not_found(),
    },
    {
      slug: 'task-changed' as const,
      status: HTTP_STATUS.preconditionFailed,
      extra: { currentTask: { ...task, status: 'done', version: task.version + 1 } },
      message: m.changed_by_another_user(),
    },
  ];
  for (const failure of failures) {
    await page.route(SET_STATUS, problemFor('PUT', failure.slug, failure.status, failure.extra));
    await taskCheckbox(page, task.title).click();
    await expect(page.getByText(failure.message)).toBeVisible();
    await expectOnlyCatalogText(page, userTexts);
    await page.unroute(SET_STATUS);
  }
});
