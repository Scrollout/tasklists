import createClient from 'openapi-fetch';
import type { components, paths } from '../generated/api';
import { MAX_TASKS } from '#lib/generated/limits.ts';
import { slugOf, type ProblemSlug } from '#lib/problems.ts';

export type TaskList = components['schemas']['TaskList'];
export type Task = components['schemas']['Task'];
export type TaskStatus = Task['status'];

interface FieldError {
  field: string;
  code: 'required' | 'too-long' | 'invalid-character';
  limit?: number;
}

interface ProblemInfo {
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

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const TASK_STATUSES: readonly unknown[] = ['open', 'done'] satisfies TaskStatus[];

function isIntegerIn(value: unknown, min: number, max = Number.MAX_SAFE_INTEGER): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value >= min && value <= max;
}

/** True if `value` matches the `Task` schema of the OpenAPI document (spec 003 FR-005). */
function isTask(value: unknown): value is Task {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
  const task = value as Record<string, unknown>;
  return (
    typeof task.id === 'string' &&
    UUID.test(task.id) &&
    typeof task.listId === 'string' &&
    UUID.test(task.listId) &&
    typeof task.title === 'string' &&
    task.title.length > 0 &&
    isIntegerIn(task.position, 1, MAX_TASKS) &&
    TASK_STATUSES.includes(task.status) &&
    isIntegerIn(task.version, 1)
  );
}

function toProblem(error: unknown, response: Response): ProblemInfo {
  const body = (typeof error === 'object' && error !== null ? error : {}) as Record<
    string,
    unknown
  >;
  return {
    slug: slugOf(body.type),
    // The body's status is advisory (RFC 9457 §3.1.3); a proxy may change only the HTTP status (FR-004).
    status: response.status,
    title: typeof body.title === 'string' ? body.title : response.statusText,
    errors: Array.isArray(body.errors) ? (body.errors as FieldError[]) : [],
    retryAfterSeconds:
      typeof body.retryAfterSeconds === 'number' ? body.retryAfterSeconds : undefined,
    // A current task outside the contract counts as missing: the user is told to reload (FR-005).
    currentTask: isTask(body.currentTask) ? body.currentTask : undefined,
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
function ifMatch(version: number): string {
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
