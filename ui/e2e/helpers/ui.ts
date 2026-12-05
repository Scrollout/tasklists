import { expect, type Locator, type Page } from '@playwright/test';
import { m } from '../../src/lib/paraglide/messages.js';
import { overwriteGetLocale, isLocale } from '../../src/lib/paraglide/runtime.js';

// `E2E_LANG=en-XA` runs the suite against the pseudo-locale (messages are read from the catalog).
const LANG = process.env.E2E_LANG;
if (LANG !== undefined && isLocale(LANG)) overwriteGetLocale(() => LANG);

const LIST_URL = /\/lists\/[0-9a-f-]{36}$/;

export { m };

/** Adds `?lang=` when a pseudo-locale run is requested. */
export function withLang(path: string): string {
  return LANG === undefined ? path : `${path}?lang=${LANG}`;
}

export const goHome = (page: Page) => page.goto(withLang('/'));
export const openList = (page: Page, listId: string) => page.goto(withLang(`/lists/${listId}`));

export const listTitleInput = (page: Page) => page.getByLabel(m.list_title_label());
export const taskTitleInput = (page: Page) => page.getByLabel(m.task_title_label());
export const createListButton = (page: Page) =>
  page.getByRole('button', { name: m.create_list_button() });
export const addTaskButton = (page: Page) =>
  page.getByRole('button', { name: m.add_task_button() });
export const taskItems = (page: Page) => page.getByRole('listitem');

export async function createListViaUi(page: Page, title: string): Promise<string> {
  await goHome(page);
  await listTitleInput(page).fill(title);
  await createListButton(page).click();
  await expect(page).toHaveURL(LIST_URL);
  return page.url().split('/').pop() ?? '';
}

export async function addTaskViaUi(page: Page, title: string): Promise<void> {
  await taskTitleInput(page).fill(title);
  await addTaskButton(page).click();
}

export const taskItem = (page: Page, title: string): Locator =>
  taskItems(page).filter({ hasText: title });

/** Matches a message that embeds a number, e.g. "Try again in 12 seconds". */
export function messageWithNumber(render: (n: number) => string): RegExp {
  const sentinel = Number.MAX_SAFE_INTEGER;
  const escaped = render(sentinel).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return new RegExp(escaped.replace(String(sentinel), '(\\d+)'));
}

/** The status checkbox of the task titled `title`. */
export const taskCheckbox = (page: Page, title: string): Locator =>
  taskItem(page, title).getByRole('checkbox');

/** Asserts the task titled `title` is shown with `status`, as text and as checkbox state. */
export async function expectTaskStatus(
  page: Page,
  title: string,
  status: 'open' | 'done',
): Promise<void> {
  const label = status === 'done' ? m.status_done() : m.status_open();
  await expect(taskItem(page, title).getByText(label, { exact: true })).toBeVisible();
  if (status === 'done') await expect(taskCheckbox(page, title)).toBeChecked();
  else await expect(taskCheckbox(page, title)).not.toBeChecked();
}
