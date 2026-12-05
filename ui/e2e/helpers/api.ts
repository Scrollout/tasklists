import { randomUUID } from 'node:crypto';
import { expect, request as playwrightRequest, type APIRequestContext } from '@playwright/test';
import { HTTP_STATUS } from '../../src/lib/problems';
import type { components } from '../../src/lib/generated/api';
import { API_PATH, BASE_URL } from './config';
import { aListTitle, aTaskTitle } from './builders';
import { randomAddress } from './fixtures';

type TaskList = components['schemas']['TaskList'];
type Task = components['schemas']['Task'];

/** Writes per setup address; stays below the server's per-address limit. */
const WRITES_PER_SETUP_ADDRESS = 20;

export async function createListViaApi(
  request: APIRequestContext,
  title: string = aListTitle(),
): Promise<TaskList> {
  const response = await request.post(`${API_PATH}/lists`, {
    headers: { 'Idempotency-Key': randomUUID() },
    data: { title },
  });
  expect(response.status()).toBe(HTTP_STATUS.created);
  return (await response.json()) as TaskList;
}

export async function addTaskViaApi(
  request: APIRequestContext,
  listId: string,
  title: string = aTaskTitle(),
): Promise<Task> {
  const response = await request.post(`${API_PATH}/lists/${listId}/tasks`, {
    headers: { 'Idempotency-Key': randomUUID() },
    data: { title },
  });
  expect(response.status()).toBe(HTTP_STATUS.created);
  return (await response.json()) as Task;
}

export async function getListViaApi(request: APIRequestContext, listId: string): Promise<TaskList> {
  const response = await request.get(`${API_PATH}/lists/${listId}`);
  expect(response.status()).toBe(HTTP_STATUS.ok);
  return (await response.json()) as TaskList;
}

/** Creates a list with `taskCount` tasks, rotating addresses so none exceeds the rate limit. */
export async function createListWithTasks(taskCount: number): Promise<TaskList> {
  let context = await playwrightRequest.newContext({
    baseURL: BASE_URL,
    extraHTTPHeaders: { 'X-Forwarded-For': randomAddress() },
  });
  let writes = 0;
  const rotateIfNeeded = async () => {
    if (writes < WRITES_PER_SETUP_ADDRESS) return;
    await context.dispose();
    context = await playwrightRequest.newContext({
      baseURL: BASE_URL,
      extraHTTPHeaders: { 'X-Forwarded-For': randomAddress() },
    });
    writes = 0;
  };
  try {
    const list = await createListViaApi(context);
    writes += 1;
    for (let added = 0; added < taskCount; added += 1) {
      await rotateIfNeeded();
      await addTaskViaApi(context, list.id);
      writes += 1;
    }
    return list;
  } finally {
    await context.dispose();
  }
}
