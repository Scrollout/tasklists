import createClient from 'openapi-fetch';
import type { components, paths } from '$lib/generated/api';
import { slugOf, type ProblemSlug } from '$lib/problems';

export type TaskList = components['schemas']['TaskList'];
export type Task = components['schemas']['Task'];
export type TaskStatus = Task['status'];

export interface FieldError {
  field: string;
  code: 'required' | 'too-long' | 'invalid-character';
  limit?: number;
}

export interface ProblemInfo {
  slug: ProblemSlug | 'unknown';
  status: number;
  title: string;
  errors: FieldError[];
  retryAfterSeconds?: number;
  /** The task as stored now (`task-changed`, `412`). */
  currentTask?: Task;
}

/** Success data, a problem from the API, or a failure to get any response. */
export type ApiResult<T> =
  { kind: 'ok'; data: T } | { kind: 'problem'; problem: ProblemInfo } | { kind: 'network' };

const API_BASE_PATH = '/api/v1';

function client() {
  // Absolute base URL: relative URLs fail outside a browser page (e.g. component tests).
  return createClient<paths>({
    baseUrl: new URL(API_BASE_PATH, globalThis.location.origin).href,
    fetch: (request) => globalThis.fetch(request),
  });
}

function toProblem(error: unknown, response: Response): ProblemInfo {
  const body = (typeof error === 'object' && error !== null ? error : {}) as Record<
    string,
    unknown
  >;
  return {
    slug: slugOf(body.type),
    status: typeof body.status === 'number' ? body.status : response.status,
    title: typeof body.title === 'string' ? body.title : response.statusText,
    errors: Array.isArray(body.errors) ? (body.errors as FieldError[]) : [],
    retryAfterSeconds:
      typeof body.retryAfterSeconds === 'number' ? body.retryAfterSeconds : undefined,
    currentTask:
      typeof body.currentTask === 'object' && body.currentTask !== null
        ? (body.currentTask as Task)
        : undefined,
  };
}

async function call<T>(
  run: () => Promise<{ data?: T; error?: unknown; response: Response }>,
): Promise<ApiResult<T>> {
  try {
    const { data, error, response } = await run();
    if (response.ok && data !== undefined) return { kind: 'ok', data };
    return { kind: 'problem', problem: toProblem(error, response) };
  } catch {
    return { kind: 'network' };
  }
}

export function createList(title: string, idempotencyKey: string): Promise<ApiResult<TaskList>> {
  return call(() =>
    client().POST('/lists', {
      params: { header: { 'Idempotency-Key': idempotencyKey } },
      body: { title },
    }),
  );
}

export function getList(listId: string): Promise<ApiResult<TaskList>> {
  return call(() => client().GET('/lists/{listId}', { params: { path: { listId } } }));
}

export function addTask(
  listId: string,
  title: string,
  idempotencyKey: string,
): Promise<ApiResult<Task>> {
  return call(() =>
    client().POST('/lists/{listId}/tasks', {
      params: { path: { listId }, header: { 'Idempotency-Key': idempotencyKey } },
      body: { title },
    }),
  );
}

/** `If-Match` value for a task version: the version as a quoted string (research R4). */
export function ifMatch(version: number): string {
  return `"${version}"`;
}

export function setTaskStatus(
  task: Pick<Task, 'listId' | 'id'>,
  status: TaskStatus,
  version: number,
  idempotencyKey: string,
): Promise<ApiResult<Task>> {
  return call(() =>
    client().PUT('/lists/{listId}/tasks/{taskId}/status', {
      params: {
        path: { listId: task.listId, taskId: task.id },
        header: { 'Idempotency-Key': idempotencyKey, 'If-Match': ifMatch(version) },
      },
      body: { status },
    }),
  );
}
