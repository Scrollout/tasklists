// Problem type slugs: defined once here (mirrors the API's problem types module).
export const PROBLEM_TYPE_BASE = 'https://tasklists.example/problems/';

export const PROBLEM_SLUGS = [
  'validation-failed',
  'malformed-request',
  'idempotency-key-missing',
  'idempotency-key-reused',
  'list-not-found',
  'task-not-found',
  'list-full',
  'precondition-required',
  'task-changed',
  'rate-limited',
  'storage-unavailable',
  'payload-too-large',
] as const;

export type ProblemSlug = (typeof PROBLEM_SLUGS)[number];

export function slugOf(typeUri: unknown): ProblemSlug | 'unknown' {
  if (typeof typeUri !== 'string' || !typeUri.startsWith(PROBLEM_TYPE_BASE)) return 'unknown';
  const slug = typeUri.slice(PROBLEM_TYPE_BASE.length);
  return (PROBLEM_SLUGS as readonly string[]).includes(slug) ? (slug as ProblemSlug) : 'unknown';
}

export const HTTP_STATUS = {
  ok: 200,
  created: 201,
  notFound: 404,
  conflict: 409,
  unprocessable: 422,
  tooManyRequests: 429,
  serviceUnavailable: 503,
} as const;
