import { expectNoA11yViolations } from './helpers/a11y';
import { addTaskViaApi, createListViaApi } from './helpers/api';
import { aListTitle, aTaskTitle } from './helpers/builders';
import { startDatabase, stopDatabase } from './helpers/db';
import { expect, test } from './helpers/fixtures';
import {
  addTaskButton,
  addTaskViaUi,
  createListButton,
  expectTaskStatus,
  goHome,
  listTitleInput,
  m,
  openList,
  taskCheckbox,
  taskItem,
  taskItems,
  taskTitleInput,
} from './helpers/ui';

// These tests stop the database: run serially, after the `main` project (see playwright.config.ts).
test.describe.configure({ mode: 'serial' });

test.afterEach(async () => {
  await startDatabase();
});

test('us1_13_task_saving_fails_then_succeeds_once', async ({ page, request }) => {
  const list = await createListViaApi(request);
  await openList(page, list.id);
  await expect(taskTitleInput(page)).toBeVisible();
  const title = aTaskTitle();

  stopDatabase();
  await addTaskViaUi(page, title);
  await expect(page.getByText(m.saving_failed())).toBeVisible();
  await expect(taskTitleInput(page)).toHaveValue(title);
  await expect(taskItems(page)).toHaveCount(0);
  await expectNoA11yViolations(page);

  await startDatabase();
  await addTaskButton(page).click();
  await expect(taskItem(page, title)).toBeVisible();
  await page.reload();
  await expect(taskItem(page, title)).toHaveCount(1);
});

test('us1_14_list_saving_fails', async ({ page }) => {
  await goHome(page);
  const title = aListTitle();
  await listTitleInput(page).fill(title);

  stopDatabase();
  await createListButton(page).click();
  await expect(page.getByText(m.saving_failed())).toBeVisible();
  await expect(listTitleInput(page)).toHaveValue(title);
  await expect(page).not.toHaveURL(/\/lists\//);
  await expectNoA11yViolations(page);
});

test('us1_15_list_loading_fails_and_offers_retry', async ({ page, request }) => {
  const list = await createListViaApi(request);

  stopDatabase();
  await openList(page, list.id);
  await expect(page.getByText(m.loading_failed())).toBeVisible();
  await expect(page.getByRole('button', { name: m.try_again() })).toBeVisible();
  await expect(page.getByText(m.empty_list())).toBeHidden();
  await expectNoA11yViolations(page);

  await startDatabase();
  await page.getByRole('button', { name: m.try_again() }).click();
  await expect(page.getByRole('heading', { level: 1, name: list.title })).toBeVisible();
});

test('us2_06_status_saving_fails_then_try_again', async ({ page, request }) => {
  const list = await createListViaApi(request);
  const task = await addTaskViaApi(request, list.id);
  await openList(page, list.id);
  await expectTaskStatus(page, task.title, 'open');

  stopDatabase();
  await taskCheckbox(page, task.title).click();
  await expect(page.getByText(m.status_saving_failed())).toBeVisible();
  await expectTaskStatus(page, task.title, 'open');
  await expectNoA11yViolations(page);

  await startDatabase();
  await page.getByRole('button', { name: m.try_again() }).click();
  await expectTaskStatus(page, task.title, 'done');
  await expect(page.getByText(m.status_saving_failed())).toBeHidden();
  await page.reload();
  await expectTaskStatus(page, task.title, 'done');
});
