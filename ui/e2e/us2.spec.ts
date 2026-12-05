import { expectNoA11yViolations } from './helpers/a11y';
import { addTaskViaApi, createListViaApi, getListViaApi } from './helpers/api';
import { expect, test } from './helpers/fixtures';
import { expectTaskStatus, m, openList, taskCheckbox, taskItems } from './helpers/ui';

/** Index of the changed task: between two others. */
const MIDDLE = 1;

/** A list with an open task in the middle, so "same position" is visible. */
async function listWithTask(request: Parameters<typeof createListViaApi>[0]) {
  const list = await createListViaApi(request);
  const before = await addTaskViaApi(request, list.id);
  const task = await addTaskViaApi(request, list.id);
  const after = await addTaskViaApi(request, list.id);
  return { list, titles: [before.title, task.title, after.title], task };
}

test('us2_01_mark_done_in_the_same_position', async ({ page, request }) => {
  const { list, titles, task } = await listWithTask(request);
  await openList(page, list.id);
  await expectTaskStatus(page, task.title, 'open');

  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'done');
  await expect(taskItems(page)).toHaveCount(titles.length);
  for (const [index, title] of titles.entries()) {
    await expect(taskItems(page).nth(index)).toContainText(title);
  }
  await expect(taskItems(page).nth(MIDDLE)).toContainText(task.title);
  await expectNoA11yViolations(page);
});

test('us2_02_done_task_stays_done_after_reload', async ({ page, request }) => {
  const { list, task } = await listWithTask(request);
  await openList(page, list.id);
  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'done');

  await page.reload();
  await expectTaskStatus(page, task.title, 'done');
  await expectNoA11yViolations(page);
});

test('us2_03_mark_open_again_and_after_reload', async ({ page, request }) => {
  const { list, titles, task } = await listWithTask(request);
  await openList(page, list.id);
  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'done');

  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'open');
  await expect(taskItems(page).nth(MIDDLE)).toContainText(task.title);
  await expect(taskItems(page)).toHaveCount(titles.length);

  await page.reload();
  await expectTaskStatus(page, task.title, 'open');
  await expectNoA11yViolations(page);
});

test('us2_04_second_concurrent_change_is_rejected_with_notice', async ({
  page,
  request,
  newUserPage,
}) => {
  const { list, task } = await listWithTask(request);
  const other = await newUserPage();
  await openList(page, list.id);
  await openList(other, list.id);
  await expectTaskStatus(page, task.title, 'open');
  await expectTaskStatus(other, task.title, 'open');

  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'done');

  await taskCheckbox(other, task.title).click();
  await expect(other.getByText(m.changed_by_another_user())).toBeVisible();
  await expectTaskStatus(other, task.title, 'done');
  await expectNoA11yViolations(other);

  await page.reload();
  await other.reload();
  await expectTaskStatus(page, task.title, 'done');
  await expectTaskStatus(other, task.title, 'done');
});

test('us2_05_change_based_on_an_old_page_is_rejected_after_change_back', async ({
  page,
  request,
  newUserPage,
}) => {
  const { list, task } = await listWithTask(request);
  const other = await newUserPage();
  await openList(page, list.id);
  await openList(other, list.id);
  await expectTaskStatus(other, task.title, 'open');

  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'done');
  await taskCheckbox(page, task.title).click();
  await expectTaskStatus(page, task.title, 'open');

  // The other page was not reloaded: it still holds the first version.
  await taskCheckbox(other, task.title).click();
  await expect(other.getByText(m.changed_by_another_user())).toBeVisible();
  await expectTaskStatus(other, task.title, 'open');
  await expectNoA11yViolations(other);

  const stored = (await getListViaApi(request, list.id)).tasks.find((t) => t.id === task.id);
  expect(stored?.status).toBe('open');
});
