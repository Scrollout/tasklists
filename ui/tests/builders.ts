// Test-data builders (Principle IX): no literal titles; lengths come from the generated limits.
import { randomUUID } from 'node:crypto';
import {
  LIST_TITLE_MAX_GRAPHEMES,
  MAX_TASKS,
  TASK_TITLE_MAX_GRAPHEMES,
} from '../src/lib/generated/limits';
import { PROBLEM_TYPE_BASE, type ProblemSlug } from '../src/lib/problems';

const UNIQUE_SUFFIX_LENGTH = 8;
const FILLER = 'a';
const COMBINING_ACUTE = '́';
const GRAPHEME_EDGE_CASES = [
  'é',
  `e${COMBINING_ACUTE}`,
  '\u{1F44D}',
  '\u{1F468}‍\u{1F469}‍\u{1F467}',
];
const SCRIPT_LIMIT_EXAMPLES = ['é', '\u{1F44D}'];

export const LISTS = {
  titleMax: LIST_TITLE_MAX_GRAPHEMES,
  taskTitleMax: TASK_TITLE_MAX_GRAPHEMES,
  maxTasks: MAX_TASKS,
};

export function uniqueTitle(prefix = 'title'): string {
  return `${prefix} ${randomUUID().slice(0, UNIQUE_SUFFIX_LENGTH)}`;
}

export function titleOfLength(length: number): string {
  return FILLER.repeat(length);
}

const BLANK_TITLE_SPACES = 3;

/** A title that is blank after trimming. */
export function aBlankTitle(): string {
  return ' '.repeat(BLANK_TITLE_SPACES);
}

export function aListTitle(): string {
  return uniqueTitle('list');
}

export function aTaskTitle(): string {
  return uniqueTitle('task');
}

export function tooLongListTitle(): string {
  return titleOfLength(LIST_TITLE_MAX_GRAPHEMES + 1);
}

export function tooLongTaskTitle(): string {
  return titleOfLength(TASK_TITLE_MAX_GRAPHEMES + 1);
}

/** A task title of exactly the limit that includes "é" and "👍". */
export function maxTaskTitleWithEdgeCases(): string {
  return (
    SCRIPT_LIMIT_EXAMPLES.join('') +
    titleOfLength(TASK_TITLE_MAX_GRAPHEMES - SCRIPT_LIMIT_EXAMPLES.length)
  );
}

export function graphemeEdgeCases(): string[] {
  return GRAPHEME_EDGE_CASES;
}

/** Text made of several grapheme edge cases, with its expected grapheme count. */
export function graphemeEdgeCasesTitle(): { value: string; graphemes: number } {
  return { value: GRAPHEME_EDGE_CASES.join(''), graphemes: GRAPHEME_EDGE_CASES.length };
}

export interface TaskDto {
  id: string;
  listId: string;
  title: string;
  position: number;
  status: 'open' | 'done';
  version: number;
}

export interface ListDto {
  id: string;
  title: string;
  createdAt: string;
  tasks: TaskDto[];
}

export function aTask(overrides: Partial<TaskDto> = {}): TaskDto {
  return {
    id: randomUUID(),
    listId: randomUUID(),
    title: aTaskTitle(),
    position: 1,
    status: 'open',
    version: 1,
    ...overrides,
  };
}

export function aList(overrides: Partial<ListDto> = {}): ListDto {
  return {
    id: randomUUID(),
    title: aListTitle(),
    createdAt: new Date(0).toISOString(),
    tasks: [],
    ...overrides,
  };
}

export function jsonResponse(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });
}

export function problemResponse(
  slug: ProblemSlug,
  status: number,
  extra: Record<string, unknown> = {},
): Response {
  return new Response(
    JSON.stringify({ type: `${PROBLEM_TYPE_BASE}${slug}`, title: slug, status, ...extra }),
    { status, headers: { 'Content-Type': 'application/problem+json' } },
  );
}

/** A generic problem (`about:blank`), as the API sends for e.g. `408` request timeouts. */
export function blankProblemResponse(status: number): Response {
  return new Response(JSON.stringify({ type: 'about:blank', title: 'error', status }), {
    status,
    headers: { 'Content-Type': 'application/problem+json' },
  });
}

/** A response without a problem body, as a proxy sends for `502` or `504`. */
export function bareResponse(status: number): Response {
  return new Response('error', { status, headers: { 'Content-Type': 'text/html' } });
}

/** Milliseconds between two consecutive instants from {@link instantAt}. */
const MS_PER_STEP = 60_000;

/** A fixed instant, `step` minutes after the Unix epoch: tests never read the clock. */
export function instantAt(step: number): Date {
  return new Date(step * MS_PER_STEP);
}

export interface RememberedListDto {
  id: string;
  title: string;
  lastUsedAt: string;
}

/** A "Your lists" entry as stored in the browser (data-model.md, browser storage). */
export function aRememberedList(overrides: Partial<RememberedListDto> = {}): RememberedListDto {
  return {
    id: randomUUID(),
    title: aListTitle(),
    lastUsedAt: instantAt(0).toISOString(),
    ...overrides,
  };
}

/** `count` entries, most recent first, with distinct `lastUsedAt` values. */
export function rememberedLists(count: number): RememberedListDto[] {
  return Array.from({ length: count }, (_, index) =>
    aRememberedList({ lastUsedAt: instantAt(count - index).toISOString() }),
  );
}
