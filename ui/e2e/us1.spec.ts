import { expectNoA11yViolations } from './helpers/a11y';
import { addTaskViaApi, createListViaApi, createListWithTasks, getListViaApi } from './helpers/api';
import {
  LIMITS,
  aBlankTitle,
  aTitleWithNul,
  aListTitle,
  aTaskTitle,
  listTitleAtLimit,
  listTitleOverLimit,
  taskTitleAtLimit,
  taskTitleAtLimitWithEdgeCases,
  taskTitleOverLimit,
  withOneCharacterChanged,
} from './helpers/builders';
import { expect, test } from './helpers/fixtures';
import {
  addTaskButton,
  addTaskViaUi,
  createListButton,
  createListViaUi,
  goHome,
  listTitleInput,
  m,
  messageWithNumber,
  openList,
  taskItem,
  taskItems,
  taskTitleInput,
} from './helpers/ui';

/** The server's write limit per address and window (test profile configuration). */
const RATE_LIMIT_WRITES = 30;
const RATE_LIMIT_WINDOW_SECONDS = 60;
const FIRST = 0;
const SECOND = 1;
const REPEATED_TASKS = 2;

test('us1_01_create_list_opens_its_page', async ({ page }) => {
  const title = aListTitle();
  await createListViaUi(page, title);
  await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible();
  await expect(page.getByText(m.empty_list())).toBeVisible();
  await expectNoA11yViolations(page);
});

test('us1_02_list_title_is_trimmed', async ({ page, request }) => {
  const title = aListTitle();
  const listId = await createListViaUi(page, `  ${title}  `);
  await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible();
  expect((await getListViaApi(request, listId)).title).toBe(title);
  await expectNoA11yViolations(page);
});

test('us1_03_blank_list_title_is_rejected', async ({ page }) => {
  await goHome(page);
  const blank = aBlankTitle();
  await listTitleInput(page).fill(blank);
  await createListButton(page).click();
  await expect(page.getByText(m.title_required())).toBeVisible();
  await expect(listTitleInput(page)).toHaveValue(blank);
  await expect(page).not.toHaveURL(/\/lists\//);
  await expectNoA11yViolations(page);
});

test('us1_04_list_title_limit', async ({ page }) => {
  await goHome(page);
  const tooLong = listTitleOverLimit();
  await listTitleInput(page).fill(tooLong);
  await createListButton(page).click();
  await expect(page.getByText(m.title_too_long({ max: LIMITS.listTitle }))).toBeVisible();
  await expect(listTitleInput(page)).toHaveValue(tooLong);
  await expect(page).not.toHaveURL(/\/lists\//);
  await expectNoA11yViolations(page);

  const atLimit = listTitleAtLimit();
  await listTitleInput(page).fill(atLimit);
  await createListButton(page).click();
  await expect(page).toHaveURL(/\/lists\//);
  await expect(page.getByRole('heading', { level: 1, name: atLimit })).toBeVisible();
});

test('us1_05_task_appended_and_field_cleared', async ({ page }) => {
  await createListViaUi(page, aListTitle());
  await expect(page.getByText(m.empty_list())).toBeVisible();
  const title = aTaskTitle();
  await addTaskViaUi(page, title);
  await expect(taskItem(page, title)).toContainText(m.status_open());
  await expect(page.getByText(m.empty_list())).toBeHidden();
  await expect(taskTitleInput(page)).toHaveValue('');
  await expectNoA11yViolations(page);
});

test('us1_06_task_shown_after_reload', async ({ page }) => {
  const listTitle = aListTitle();
  const title = aTaskTitle();
  await createListViaUi(page, listTitle);
  await addTaskViaUi(page, title);
  await expect(taskItem(page, title)).toBeVisible();
  await page.reload();
  await expect(page.getByRole('heading', { level: 1, name: listTitle })).toBeVisible();
  await expect(taskItem(page, title)).toHaveCount(1);
  await expectNoA11yViolations(page);
});

test('us1_07_tasks_keep_their_order_after_reload', async ({ page }) => {
  const first = aTaskTitle();
  const second = aTaskTitle();
  await createListViaUi(page, aListTitle());
  await addTaskViaUi(page, first);
  await expect(taskItem(page, first)).toBeVisible();
  await addTaskViaUi(page, second);
  await expect(taskItem(page, second)).toBeVisible();
  await page.reload();
  await expect(taskItems(page).nth(FIRST)).toContainText(first);
  await expect(taskItems(page).nth(SECOND)).toContainText(second);
  await expectNoA11yViolations(page);
});

test('us1_08_blank_task_title_is_rejected', async ({ page }) => {
  await createListViaUi(page, aListTitle());
  const blank = aBlankTitle();
  await taskTitleInput(page).fill(blank);
  await addTaskButton(page).click();
  await expect(page.getByText(m.title_required())).toBeVisible();
  await expect(taskTitleInput(page)).toHaveValue(blank);
  await expect(taskItems(page)).toHaveCount(0);
  await expectNoA11yViolations(page);
});

test('us1_09_task_title_limit', async ({ page }) => {
  await createListViaUi(page, aListTitle());
  const tooLong = taskTitleOverLimit();
  await taskTitleInput(page).fill(tooLong);
  await addTaskButton(page).click();
  await expect(page.getByText(m.title_too_long({ max: LIMITS.taskTitle }))).toBeVisible();
  await expect(taskTitleInput(page)).toHaveValue(tooLong);
  await expect(taskItems(page)).toHaveCount(0);
  await expectNoA11yViolations(page);

  await addTaskViaUi(page, taskTitleAtLimit());
  await expect(taskItems(page)).toHaveCount(1);
});

test('us1_10_accented_and_emoji_count_as_one_character', async ({ page }) => {
  await createListViaUi(page, aListTitle());
  await addTaskViaUi(page, taskTitleAtLimitWithEdgeCases());
  await expect(taskItems(page)).toHaveCount(1);
  await expect(page.getByText(m.title_too_long({ max: LIMITS.taskTitle }))).toBeHidden();
  await expectNoA11yViolations(page);
});

test('us1_11_repeated_titles_are_separate', async ({ page }) => {
  const listTitle = aListTitle();
  const taskTitle = aTaskTitle();
  const firstListId = await createListViaUi(page, listTitle);
  await addTaskViaUi(page, taskTitle);
  await expect(taskItems(page)).toHaveCount(1);
  await addTaskViaUi(page, taskTitle);
  await expect(taskItems(page)).toHaveCount(REPEATED_TASKS);
  await expect(taskItems(page).filter({ hasText: taskTitle })).toHaveCount(REPEATED_TASKS);

  const secondListId = await createListViaUi(page, listTitle);
  expect(secondListId).not.toBe(firstListId);
  await expect(page.getByRole('heading', { level: 1, name: listTitle })).toBeVisible();
  await expectNoA11yViolations(page);
});

test('us1_12_unknown_list_shows_not_found', async ({ page }) => {
  await openList(page, crypto.randomUUID());
  await expect(page.getByText(m.list_not_found())).toBeVisible();
  await expectNoA11yViolations(page);
  await page.getByRole('link', { name: m.create_new_list() }).click();
  await expect(listTitleInput(page)).toBeVisible();
});

test('us1_12_address_that_is_no_list_id_shows_not_found', async ({ page }) => {
  await openList(page, 'not-a-list-id');
  await expect(page.getByText(m.list_not_found())).toBeVisible();
  await expect(page.getByRole('button', { name: m.try_again() })).toHaveCount(0);
  await page.getByRole('link', { name: m.create_new_list() }).click();
  await expect(listTitleInput(page)).toBeVisible();
});

test('us1_16_same_task_submission_twice_stores_one', async ({ page }) => {
  const listId = await createListViaUi(page, aListTitle());
  const title = aTaskTitle();
  const bodies: { id: string }[] = [];
  await page.route('**/api/v1/lists/*/tasks', async (route) => {
    if (route.request().method() !== 'POST') return route.fallback();
    // The same request (same Idempotency-Key) reaches the server twice.
    const first = await route.fetch();
    const second = await route.fetch();
    bodies.push((await first.json()) as { id: string }, (await second.json()) as { id: string });
    return route.fulfill({ response: second });
  });
  await addTaskViaUi(page, title);
  await expect(taskItem(page, title)).toBeVisible();
  expect(bodies[SECOND].id).toBe(bodies[FIRST].id);
  await openList(page, listId);
  await expect(taskItem(page, title)).toHaveCount(1);
  await expectNoA11yViolations(page);
});

test('us1_17_same_list_submission_twice_creates_one', async ({ page }) => {
  await goHome(page);
  const title = aListTitle();
  const ids: string[] = [];
  await page.route('**/api/v1/lists', async (route) => {
    if (route.request().method() !== 'POST') return route.fallback();
    const first = await route.fetch();
    const second = await route.fetch();
    ids.push(
      ((await first.json()) as { id: string }).id,
      ((await second.json()) as { id: string }).id,
    );
    return route.fulfill({ response: second });
  });
  await listTitleInput(page).fill(title);
  await createListButton(page).click();
  await expect(page).toHaveURL(/\/lists\//);
  expect(ids[SECOND]).toBe(ids[FIRST]);
  await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible();
  await expectNoA11yViolations(page);
});

test('us1_18_two_users_add_tasks_at_the_same_time', async ({ page, newUserPage }) => {
  const other = await newUserPage();
  const listId = await createListViaUi(page, aListTitle());
  await openList(other, listId);
  await expect(taskTitleInput(other)).toBeVisible();
  const mine = aTaskTitle();
  const theirs = aTaskTitle();
  await Promise.all([addTaskViaUi(page, mine), addTaskViaUi(other, theirs)]);
  await expect(taskItem(page, mine)).toBeVisible();
  await expect(taskItem(other, theirs)).toBeVisible();
  for (const user of [page, other]) {
    await user.reload();
    await expect(taskItem(user, mine)).toHaveCount(1);
    await expect(taskItem(user, theirs)).toHaveCount(1);
  }
  await expectNoA11yViolations(page);
});

test('us1_19_second_user_opens_the_list_and_adds_a_task', async ({
  page,
  newUserPage,
  request,
}) => {
  const list = await createListViaApi(request);
  const other = await newUserPage();
  await openList(other, list.id);
  await expect(other.getByRole('heading', { level: 1, name: list.title })).toBeVisible();
  const title = aTaskTitle();
  await addTaskViaUi(other, title);
  await expect(taskItem(other, title)).toBeVisible();
  await openList(page, list.id);
  await expect(taskItem(page, title)).toHaveCount(1);
  await expectNoA11yViolations(other);
});

test('us1_20_changed_address_shows_not_found', async ({ page, request }) => {
  const before = await createListViaApi(request);
  const after = await createListViaApi(request);
  for (const list of [before, after]) {
    await openList(page, withOneCharacterChanged(list.id));
    await expect(page.getByText(m.list_not_found())).toBeVisible();
    // The only link offered creates a new list; nothing lists or searches lists.
    await expect(page.getByRole('link')).toHaveCount(1);
    await expect(page.getByRole('link', { name: m.create_new_list() })).toBeVisible();
  }
  await expectNoA11yViolations(page);
  await goHome(page);
  await expect(page.getByRole('link')).toHaveCount(0);
});

test('us1_21_list_is_full_at_the_task_limit', async ({ page }) => {
  const list = await createListWithTasks(LIMITS.maxTasks - 1);
  await openList(page, list.id);
  await expect(taskItems(page)).toHaveCount(LIMITS.maxTasks - 1);
  const last = aTaskTitle();
  await addTaskViaUi(page, last);
  await expect(taskItems(page)).toHaveCount(LIMITS.maxTasks);
  await expect(taskItem(page, last)).toBeVisible();

  const rejected = aTaskTitle();
  await addTaskViaUi(page, rejected);
  await expect(page.getByText(m.list_full({ max: LIMITS.maxTasks }))).toBeVisible();
  await expect(taskTitleInput(page)).toHaveValue(rejected);
  await expect(taskItems(page)).toHaveCount(LIMITS.maxTasks);
  await expectNoA11yViolations(page);
});

test('us1_22_two_users_race_for_the_last_slot', async ({ page, newUserPage }) => {
  const list = await createListWithTasks(LIMITS.maxTasks - 1);
  const other = await newUserPage();
  await openList(page, list.id);
  await openList(other, list.id);
  await expect(taskItems(page)).toHaveCount(LIMITS.maxTasks - 1);
  await expect(taskItems(other)).toHaveCount(LIMITS.maxTasks - 1);
  const mine = aTaskTitle();
  const theirs = aTaskTitle();
  await Promise.all([addTaskViaUi(page, mine), addTaskViaUi(other, theirs)]);

  const full = m.list_full({ max: LIMITS.maxTasks });
  const fullMessages = () =>
    Promise.all([page.getByText(full).count(), other.getByText(full).count()]).then(
      ([a, b]) => a + b,
    );
  await expect.poll(fullMessages).toBe(1);

  const [loser, loserText] =
    (await page.getByText(full).count()) > 0 ? [page, mine] : [other, theirs];
  await expect(taskTitleInput(loser)).toHaveValue(loserText);
  await page.reload();
  await expect(taskItems(page)).toHaveCount(LIMITS.maxTasks);
  await expectNoA11yViolations(loser);
});

test('us1_23_rate_limit_rejects_the_31st_write', async ({ page, request }) => {
  // Setup writes share this test's X-Forwarded-For with the page: 1 list + 29 tasks.
  const list = await createListViaApi(request);
  for (let written = 1; written < RATE_LIMIT_WRITES; written += 1) {
    await addTaskViaApi(request, list.id);
  }
  await openList(page, list.id);
  await expect(taskItems(page)).toHaveCount(RATE_LIMIT_WRITES - 1);

  const title = aTaskTitle();
  await addTaskViaUi(page, title);
  const message = page.getByText(messageWithNumber((seconds) => m.too_many_requests({ seconds })));
  await expect(message).toBeVisible();
  const seconds = Number(
    (await message.textContent())?.match(
      messageWithNumber((n) => m.too_many_requests({ seconds: n })),
    )?.[SECOND],
  );
  expect(seconds).toBeGreaterThan(0);
  expect(seconds).toBeLessThanOrEqual(RATE_LIMIT_WINDOW_SECONDS);
  await expect(taskTitleInput(page)).toHaveValue(title);
  await expect(taskItem(page, title)).toHaveCount(0);
  await expectNoA11yViolations(page);
});

test('us1_24_title_with_nul_is_rejected', async ({ page }) => {
  await goHome(page);
  const listTitle = aTitleWithNul();
  await listTitleInput(page).fill(listTitle);
  await createListButton(page).click();
  await expect(page.getByText(m.title_invalid_character())).toBeVisible();
  await expect(listTitleInput(page)).toHaveValue(listTitle);
  await expect(page).not.toHaveURL(/\/lists\//);

  await createListViaUi(page, aListTitle());
  const taskTitle = aTitleWithNul();
  await taskTitleInput(page).fill(taskTitle);
  await addTaskButton(page).click();
  await expect(page.getByText(m.title_invalid_character())).toBeVisible();
  await expect(taskTitleInput(page)).toHaveValue(taskTitle);
  await expect(taskItems(page)).toHaveCount(0);
  await expectNoA11yViolations(page);
});
