// RFC 9457 problem responses for `page.route`, so error states are reached without stopping the
// database. Type URIs come from the generated problem module (Principle IX).
import type { Route } from '@playwright/test';
import { PROBLEM_TYPE_BASE, type ProblemSlug } from '../../src/lib/problems';

/** Fulfills `route` with the problem `slug` at `status`, plus any extension members. */
export function fulfillProblem(
  route: Route,
  slug: ProblemSlug,
  status: number,
  extra: Record<string, unknown> = {},
): Promise<void> {
  return route.fulfill({
    status,
    contentType: 'application/problem+json',
    body: JSON.stringify({ type: `${PROBLEM_TYPE_BASE}${slug}`, title: slug, status, ...extra }),
  });
}

/** A `validation-failed` body for one title error. */
export function titleError(
  code: 'required' | 'too-long' | 'invalid-character',
  limit?: number,
): Record<string, unknown> {
  return { errors: [{ field: 'title', code, ...(limit === undefined ? {} : { limit }) }] };
}
