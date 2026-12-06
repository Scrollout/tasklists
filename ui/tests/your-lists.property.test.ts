import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import {
  MAX_REMEMBERED_LISTS,
  YOUR_LISTS_STORAGE_KEY,
  loadYourLists,
  rememberList,
  type RememberedList,
} from '../src/lib/your-lists';
import {
  anInstantArb,
  aRememberedListArb,
  aRememberedListsArb,
  aStoredEntriesArb,
  aStoredTextArb,
  LIMIT_OVERSHOOT_FACTOR,
  UUID,
} from './arbitraries';
import { memoryStorage, storageFailingAt } from './helpers';

/**
 * Storage calls one `rememberList` makes at most: the writability probe (set, remove), the read,
 * and the write. A failure is generated at each of them, and one call past them.
 */
const STORAGE_CALLS_PER_REMEMBER = 4;
/** Commands per generated sequence: enough to push a full set of lists past the limit. */
const COMMANDS_MAX = MAX_REMEMBERED_LISTS * LIMIT_OVERSHOOT_FACTOR;

/** Storage holding `text` under the remembered-lists key, or nothing if `text` is null. */
function storageWith(text: string | null): Storage {
  return memoryStorage(text === null ? {} : { [YOUR_LISTS_STORAGE_KEY]: text });
}

/** Model of the remembered lists (data-model.md, Models): IDs and titles, most recent first. */
interface ListsModel {
  lists: { id: string; title: string }[];
}

interface ListsReal {
  storage: Storage;
}

/** `Remember(list)`: the list moves to the front (or is added); at most 50 remain. */
class RememberCommand implements fc.Command<ListsModel, ListsReal> {
  constructor(
    readonly list: RememberedList,
    readonly now: Date,
  ) {}
  check = () => true;
  run(model: ListsModel, real: ListsReal): void {
    rememberList(this.list, this.now, real.storage);
    model.lists = [
      { id: this.list.id, title: this.list.title },
      ...model.lists.filter((other) => other.id !== this.list.id),
    ].slice(0, MAX_REMEMBERED_LISTS);
  }
  toString = () => `Remember(${this.list.id})`;
}

/** `Load`: the real lists equal the model's IDs and titles, in order. */
class LoadCommand implements fc.Command<ListsModel, ListsReal> {
  check = () => true;
  run(model: ListsModel, real: ListsReal): void {
    const loaded = loadYourLists(real.storage)?.map(({ id, title }) => ({ id, title }));
    expect(loaded).toEqual(model.lists);
  }
  toString = () => 'Load';
}

function isValidEntry(entry: RememberedList): boolean {
  return (
    UUID.test(entry.id) && entry.title.length > 0 && !Number.isNaN(Date.parse(entry.lastUsedAt))
  );
}

describe('Remembered lists survive any stored data (spec 003 US2, FR-006)', () => {
  it('us2_01 any stored text loads as at most 50 valid lists, each once, or as unavailable', () => {
    fc.assert(
      fc.property(aStoredTextArb, (text) => {
        const lists = loadYourLists(storageWith(text));
        if (lists === null) return;
        expect(lists.length).toBeLessThanOrEqual(MAX_REMEMBERED_LISTS);
        expect(lists.every(isValidEntry)).toBe(true);
        expect(new Set(lists.map((list) => list.id)).size).toBe(lists.length);
      }),
    );
  });

  it('us2_02 a mixed stored array loads as its first 50 valid lists, first of each ID, in order', () => {
    fc.assert(
      fc.property(aStoredEntriesArb, (entries) => {
        const seen = new Set<string>();
        const expected: unknown[] = [];
        for (const { entry, valid } of entries) {
          if (!valid) continue;
          const { id } = entry as RememberedList;
          if (seen.has(id)) continue;
          seen.add(id);
          expected.push(entry);
        }
        const text = JSON.stringify(entries.map(({ entry }) => entry));
        expect(loadYourLists(storageWith(text))).toEqual(expected.slice(0, MAX_REMEMBERED_LISTS));
      }),
    );
  });

  it('us2_03 any sequence of creating, opening, and loading lists matches the model', () => {
    fc.assert(
      fc.property(
        aRememberedListsArb.chain((initial) =>
          fc.tuple(
            fc.constant(initial),
            fc.commands(
              [
                fc
                  .tuple(
                    fc.oneof(
                      // Lists already remembered move to the front; new ones are added.
                      ...(initial.length > 0 ? [fc.constantFrom(...initial)] : []),
                      aRememberedListArb,
                    ),
                    anInstantArb,
                  )
                  .map(([list, now]) => new RememberCommand(list, now)),
                fc.constant(new LoadCommand()),
              ],
              { maxCommands: COMMANDS_MAX, size: 'max' },
            ),
          ),
        ),
        ([initial, commands]) => {
          const storage = memoryStorage({ [YOUR_LISTS_STORAGE_KEY]: JSON.stringify(initial) });
          const model: ListsModel = { lists: initial.map(({ id, title }) => ({ id, title })) };
          fc.modelRun(() => ({ model, real: { storage } }), commands);
          new LoadCommand().run(model, { storage });
        },
      ),
    );
  });

  it('us2_04 storage that fails at any call never stops loading or remembering', () => {
    fc.assert(
      fc.property(
        aStoredTextArb,
        aRememberedListArb,
        anInstantArb,
        fc.integer({ min: 1, max: STORAGE_CALLS_PER_REMEMBER + 1 }),
        (text, list, now, failingCall) => {
          const initial: Record<string, string> =
            text === null ? {} : { [YOUR_LISTS_STORAGE_KEY]: text };
          expect(() =>
            loadYourLists(storageFailingAt(failingCall, memoryStorage(initial))),
          ).not.toThrow();
          expect(() =>
            rememberList(list, now, storageFailingAt(failingCall, memoryStorage(initial))),
          ).not.toThrow();
        },
      ),
    );
  });
});
