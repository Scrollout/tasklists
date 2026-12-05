// Emits src/lib/generated/limits.ts and src/lib/generated/problems.ts from the OpenAPI document
// (Principle IX: one source of truth).
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';

interface Schema {
  'x-max-graphemes'?: number;
  maxItems?: number;
  enum?: unknown[];
  properties?: Record<string, Schema>;
}
interface OpenApi {
  components: { schemas: Record<string, Schema> };
}

const here = dirname(fileURLToPath(import.meta.url));
const specPath = resolve(here, '../../openapi/openapi.yaml');
const outPath = resolve(here, '../src/lib/generated/limits.ts');
const problemsPath = resolve(here, '../src/lib/generated/problems.ts');
/** RFC 9457 type of generic HTTP errors; it has no slug. */
const GENERIC_PROBLEM_TYPE = 'about:blank';
const SLUG_SEPARATOR = '/';

const spec = parse(readFileSync(specPath, 'utf8')) as OpenApi;
const schemas = spec.components.schemas;

function need(value: number | undefined, what: string): number {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 1) {
    throw new Error(`openapi.yaml: ${what} is missing or not a positive integer`);
  }
  return value;
}

const listTitleMax = need(schemas.ListTitle?.['x-max-graphemes'], 'ListTitle x-max-graphemes');
const taskTitleMax = need(schemas.TaskTitle?.['x-max-graphemes'], 'TaskTitle x-max-graphemes');
const maxTasks = need(schemas.TaskList?.properties?.tasks?.maxItems, 'TaskList.tasks maxItems');

const source = `// Generated from openapi/openapi.yaml by scripts/generate-limits.ts. Do not edit.
export const LIST_TITLE_MAX_GRAPHEMES = ${listTitleMax};
export const TASK_TITLE_MAX_GRAPHEMES = ${taskTitleMax};
export const MAX_TASKS = ${maxTasks};
`;

const typeUris = schemas.Problem?.properties?.type?.enum;
if (!Array.isArray(typeUris) || typeUris.some((uri) => typeof uri !== 'string')) {
  throw new Error('openapi.yaml: Problem.type enum is missing or not a list of URIs');
}
const contractUris = (typeUris as string[]).filter((uri) => uri !== GENERIC_PROBLEM_TYPE);
const bases = new Set(
  contractUris.map((uri) => uri.slice(0, uri.lastIndexOf(SLUG_SEPARATOR) + SLUG_SEPARATOR.length)),
);
if (bases.size !== 1) {
  throw new Error(
    `openapi.yaml: Problem.type URIs need one base URI, found ${[...bases].join(', ')}`,
  );
}
const [base] = bases;
const slugs = contractUris.map((uri) => uri.slice(base.length));

const problems = `// Generated from openapi/openapi.yaml by scripts/generate-limits.ts. Do not edit.
export const PROBLEM_TYPE_URIS = ${JSON.stringify(typeUris)} as const;
export const PROBLEM_TYPE_BASE = ${JSON.stringify(base)};
export const PROBLEM_SLUGS = ${JSON.stringify(slugs)} as const;
`;

mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, source);
writeFileSync(problemsPath, problems);
