import { expectNoA11yViolations } from './helpers/a11y';
import { addTaskViaApi, createListViaApi } from './helpers/api';
import { aListTitle, aTaskTitle, rememberedLists } from './helpers/builders';
import { expect, test } from './helpers/fixtures';
import { MAX_REMEMBERED_LISTS } from '../src/lib/your-lists';
import {
  addTaskViaUi,
  blockSiteData,
  createListViaUi,
  expectTaskStatus,
  goHome,
  m,
  openList,
  seedYourLists,
  taskCheckbox,
  taskItem,
  yourLists,
  yourListsLinks,
} from './helpers/ui';

test('us3_01_created_list_is_shown_and_opens_its_page', async ({ page }) => {
  const title = aListTitle();
  const id = await createListViaUi(page, title);

  await goHome(page);
  await expect(yourListsLinks(page)).toHaveText([title]);
  await expectNoA11yViolations(page);

  await yourListsLinks(page).first().click();
  await expect(page).toHaveURL(new RegExp(`/lists/${id}$`));
  await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible();
});

test('us3_02_opened_list_is_shown_above_the_created_one', async ({ page, request }) => {
  const created = aListTitle();
  await createListViaUi(page, created);
  // "Work" reaches this browser as a shared link: created elsewhere, opened here.
  const shared = await createListViaApi(request);
  await openList(page, shared.id);
  await expect(page.getByRole('heading', { level: 1, name: shared.title })).toBeVisible();

  await goHome(page);
  await expect(yourListsLinks(page)).toHaveText([shared.title, created]);
  await expectNoA11yViolations(page);
});

test('us3_03_new_browser_shows_no_your_lists', async ({ page }) => {
  await goHome(page);
  await expect(page.getByRole('heading', { level: 1, name: m.home_heading() })).toBeVisible();
  await expect(yourLists(page)).toHaveCount(0);
  await expectNoA11yViolations(page);
});

test('us3_04_other_browser_does_not_see_the_list', async ({ page, newUserPage }) => {
  const title = aListTitle();
  await createListViaUi(page, title);
  await goHome(page);
  await expect(yourListsLinks(page)).toHaveText([title]);

  const other = await newUserPage();
  await goHome(other);
  await expect(other.getByRole('heading', { level: 1, name: m.home_heading() })).toBeVisible();
  await expect(yourLists(other)).toHaveCount(0);
  await expect(other.getByText(title)).toHaveCount(0);
  await expectNoA11yViolations(other);
});

test('us3_05_51st_list_drops_the_least_recently_used', async ({ page, request }) => {
  const remembered = rememberedLists(MAX_REMEMBERED_LISTS);
  await goHome(page);
  await seedYourLists(page, remembered);
  const oldest = remembered[remembered.length - 1];

  const newest = await createListViaApi(request);
  await openList(page, newest.id);
  await expect(page.getByRole('heading', { level: 1, name: newest.title })).toBeVisible();

  await goHome(page);
  await expect(yourListsLinks(page)).toHaveCount(MAX_REMEMBERED_LISTS);
  await expect(yourListsLinks(page).first()).toHaveText(newest.title);
  await expect(yourLists(page).getByText(oldest.title)).toHaveCount(0);
  await expect(yourListsLinks(page)).toHaveText([
    newest.title,
    ...remembered.slice(0, -1).map((entry) => entry.title),
  ]);
  await expectNoA11yViolations(page);
});

test('us3_06_blocked_site_data_hides_your_lists_and_the_rest_works', async ({ page, request }) => {
  await blockSiteData(page);
  const title = aListTitle();
  await createListViaUi(page, title);
  await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible();

  const task = aTaskTitle();
  await addTaskViaUi(page, task);
  await expect(taskItem(page, task)).toBeVisible();
  await taskCheckbox(page, task).click();
  await expectTaskStatus(page, task, 'done');

  // Opening a list created elsewhere also works without storage.
  const shared = await createListViaApi(request);
  await addTaskViaApi(request, shared.id);
  await openList(page, shared.id);
  await expect(page.getByRole('heading', { level: 1, name: shared.title })).toBeVisible();

  await goHome(page);
  await expect(page.getByRole('heading', { level: 1, name: m.home_heading() })).toBeVisible();
  await expect(yourLists(page)).toHaveCount(0);
  await expectNoA11yViolations(page);
});
