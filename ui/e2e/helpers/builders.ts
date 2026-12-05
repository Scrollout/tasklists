// Test-data builders (Principle IX): unique titles per test; lengths from the generated limits.
import { randomUUID } from 'node:crypto';
import {
  LIST_TITLE_MAX_GRAPHEMES,
  MAX_TASKS,
  TASK_TITLE_MAX_GRAPHEMES,
} from '../../src/lib/generated/limits';

const UNIQUE_SUFFIX_LENGTH = 8;
const FILLER = 'a';
/** Graphemes that are many UTF-16 units or code points but count as one character. */
const SCRIPT_LIMIT_EXAMPLES = ['é', '\u{1F44D}'];

export const LIMITS = {
  listTitle: LIST_TITLE_MAX_GRAPHEMES,
  taskTitle: TASK_TITLE_MAX_GRAPHEMES,
  maxTasks: MAX_TASKS,
};

export function uniqueTitle(prefix: string): string {
  return `${prefix} ${randomUUID().slice(0, UNIQUE_SUFFIX_LENGTH)}`;
}

const BLANK_TITLE_SPACES = 3;

/** A title that is blank after trimming. */
export const aBlankTitle = () => ' '.repeat(BLANK_TITLE_SPACES);
/** A title holding the NUL character, which storage cannot hold. */
export const aTitleWithNul = () => `${uniqueTitle('nul')}\u0000${uniqueTitle('nul')}`;
export const aListTitle = () => uniqueTitle('list');
export const aTaskTitle = () => uniqueTitle('task');

export function titleOfLength(length: number): string {
  return FILLER.repeat(length);
}

export const listTitleAtLimit = () => titleOfLength(LIMITS.listTitle);
export const listTitleOverLimit = () => titleOfLength(LIMITS.listTitle + 1);
export const taskTitleAtLimit = () => titleOfLength(LIMITS.taskTitle);
export const taskTitleOverLimit = () => titleOfLength(LIMITS.taskTitle + 1);

/** Exactly the task limit in graphemes, including "é" and "👍". */
export function taskTitleAtLimitWithEdgeCases(): string {
  return (
    SCRIPT_LIMIT_EXAMPLES.join('') + titleOfLength(LIMITS.taskTitle - SCRIPT_LIMIT_EXAMPLES.length)
  );
}

/** Same ID with its last character changed (still a well-formed address, matches no list). */
export function withOneCharacterChanged(id: string): string {
  const last = id.slice(-1);
  const replacement = last === '0' ? '1' : '0';
  return id.slice(0, -1) + replacement;
}

/** Milliseconds between two consecutive `lastUsedAt` values in {@link rememberedLists}. */
const MS_PER_STEP = 60_000;

/** `count` "Your lists" entries for lists that need not exist, most recent first. */
export function rememberedLists(
  count: number,
): { id: string; title: string; lastUsedAt: string }[] {
  return Array.from({ length: count }, (_, index) => ({
    id: randomUUID(),
    title: aListTitle(),
    lastUsedAt: new Date((count - index) * MS_PER_STEP).toISOString(),
  }));
}
