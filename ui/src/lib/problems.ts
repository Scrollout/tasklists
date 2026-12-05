// Problem type slugs and base URI come from the OpenAPI document (generated; Principle IX).
import { PROBLEM_SLUGS, PROBLEM_TYPE_BASE } from '#lib/generated/problems.ts';

export { PROBLEM_TYPE_BASE };

export type ProblemSlug = (typeof PROBLEM_SLUGS)[number];

export function slugOf(typeUri: unknown): ProblemSlug | 'unknown' {
  if (typeof typeUri !== 'string' || !typeUri.startsWith(PROBLEM_TYPE_BASE)) return 'unknown';
  const slug = typeUri.slice(PROBLEM_TYPE_BASE.length);
  return (PROBLEM_SLUGS as readonly string[]).includes(slug) ? (slug as ProblemSlug) : 'unknown';
}

export const HTTP_STATUS = {
  ok: 200,
  created: 201,
  badRequest: 400,
  notFound: 404,
  requestTimeout: 408,
  conflict: 409,
  preconditionFailed: 412,
  unprocessable: 422,
  tooManyRequests: 429,
  internalServerError: 500,
  badGateway: 502,
  serviceUnavailable: 503,
  gatewayTimeout: 504,
} as const;
