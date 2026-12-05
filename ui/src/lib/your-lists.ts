// "Your lists": lists created or opened in this browser, kept only in `localStorage`
// (research R10; data-model.md, browser storage; FR-025 to FR-029). Never sent to the API.

/** Storage key; the version suffix changes if the stored shape changes. */
export const YOUR_LISTS_STORAGE_KEY = 'tasklists.yourLists.v1';

/** Most lists remembered per browser (FR-025); the least recently used one is dropped. */
export const MAX_REMEMBERED_LISTS = 50;

/** Key written and removed once to check that the browser allows storage. */
const PROBE_KEY = 'tasklists.probe';

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export interface RememberedList {
  id: string;
  title: string;
  /** ISO 8601 UTC time of the last create or open in this browser. */
  lastUsedAt: string;
}

/** `localStorage`, or `null` if the browser denies it (reading it can throw). */
function browserStorage(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

/** True if `storage` accepts a write: blocked or full storage throws. */
function writable(storage: Storage): boolean {
  try {
    storage.setItem(PROBE_KEY, PROBE_KEY);
    storage.removeItem(PROBE_KEY);
    return true;
  } catch {
    return false;
  }
}

function isRememberedList(value: unknown): value is RememberedList {
  if (typeof value !== 'object' || value === null) return false;
  const entry = value as Record<string, unknown>;
  return (
    typeof entry.id === 'string' &&
    UUID.test(entry.id) &&
    typeof entry.title === 'string' &&
    entry.title.length > 0 &&
    typeof entry.lastUsedAt === 'string' &&
    !Number.isNaN(Date.parse(entry.lastUsedAt))
  );
}

/**
 * The stored entries, or `null` if the stored value is not JSON or not an array. Invalid
 * entries and repeats of a list are dropped, and at most {@link MAX_REMEMBERED_LISTS} are kept
 * (the stored order is most recent first), so one bad entry cannot disable "Your lists".
 */
function parse(text: string | null): RememberedList[] | null {
  if (text === null) return [];
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return null;
  }
  if (!Array.isArray(value)) return null;
  const seen = new Set<string>();
  const entries: RememberedList[] = [];
  for (const entry of value) {
    if (!isRememberedList(entry) || seen.has(entry.id)) continue;
    seen.add(entry.id);
    entries.push(entry);
    if (entries.length === MAX_REMEMBERED_LISTS) break;
  }
  return entries;
}

/**
 * The remembered lists, most recent first, or `null` if this browser cannot keep them:
 * storage is denied, or the stored value is unparsable or not an array (FR-029).
 */
export function loadYourLists(storage: Storage | null = browserStorage()): RememberedList[] | null {
  if (storage === null || !writable(storage)) return null;
  try {
    return parse(storage.getItem(YOUR_LISTS_STORAGE_KEY));
  } catch {
    return null;
  }
}

/**
 * Moves `list` to the front (or inserts it), stamped with `now`, keeping at most
 * {@link MAX_REMEMBERED_LISTS}. Writes nothing if the lists are unavailable.
 */
export function rememberList(
  list: { id: string; title: string },
  now: Date,
  storage: Storage | null = browserStorage(),
): void {
  const current = loadYourLists(storage);
  if (storage === null || current === null) return;
  const entry: RememberedList = { id: list.id, title: list.title, lastUsedAt: now.toISOString() };
  const next = [entry, ...current.filter((other) => other.id !== list.id)].slice(
    0,
    MAX_REMEMBERED_LISTS,
  );
  try {
    storage.setItem(YOUR_LISTS_STORAGE_KEY, JSON.stringify(next));
  } catch {
    // Storage became full or blocked: "Your lists" stays as it was; nothing else depends on it.
  }
}
