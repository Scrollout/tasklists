import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  MAX_REMEMBERED_LISTS,
  YOUR_LISTS_STORAGE_KEY,
  loadYourLists,
  rememberList,
} from '../src/lib/your-lists';
import { aList, aRememberedList, instantAt, rememberedLists } from './builders';
import { denyLocalStorage, stubFetch, throwingStorage } from './helpers';

const LATER = 2;

const stored = () => localStorage.getItem(YOUR_LISTS_STORAGE_KEY);
const store = (value: unknown) =>
  localStorage.setItem(YOUR_LISTS_STORAGE_KEY, JSON.stringify(value));

beforeEach(() => localStorage.clear());

describe('your lists (browser storage, research R10)', () => {
  it('is empty when nothing is remembered', () => {
    expect(loadYourLists()).toEqual([]);
  });

  it('remembers a list with its title and the time it was used', () => {
    const list = aList();
    rememberList(list, instantAt(1));
    expect(loadYourLists()).toEqual([
      { id: list.id, title: list.title, lastUsedAt: instantAt(1).toISOString() },
    ]);
    expect(JSON.parse(stored() ?? 'null')).toEqual(loadYourLists());
  });

  it('inserts a new list at the front', () => {
    const first = aList();
    const second = aList();
    rememberList(first, instantAt(1));
    rememberList(second, instantAt(LATER));
    expect(loadYourLists()?.map((entry) => entry.id)).toEqual([second.id, first.id]);
  });

  it('moves a known list to the front with its latest title and time', () => {
    const first = aList();
    const second = aList();
    rememberList(first, instantAt(0));
    rememberList(second, instantAt(1));
    const renamed = { ...first, title: aList().title };
    rememberList(renamed, instantAt(LATER));
    expect(loadYourLists()).toEqual([
      { id: first.id, title: renamed.title, lastUsedAt: instantAt(LATER).toISOString() },
      { id: second.id, title: second.title, lastUsedAt: instantAt(1).toISOString() },
    ]);
  });

  it(`keeps at most ${MAX_REMEMBERED_LISTS} lists and drops the least recently used`, () => {
    const full = rememberedLists(MAX_REMEMBERED_LISTS);
    store(full);
    const newest = aList();
    rememberList(newest, instantAt(MAX_REMEMBERED_LISTS + 1));
    const ids = loadYourLists()?.map((entry) => entry.id);
    expect(ids).toHaveLength(MAX_REMEMBERED_LISTS);
    expect(ids?.[0]).toBe(newest.id);
    expect(ids).not.toContain(full[full.length - 1].id);
    expect(ids?.slice(1)).toEqual(full.slice(0, -1).map((entry) => entry.id));
  });

  it('is unavailable and writes nothing when storage throws', () => {
    const storage = throwingStorage();
    expect(loadYourLists(storage)).toBeNull();
    expect(() => rememberList(aList(), instantAt(1), storage)).not.toThrow();
  });

  it('is unavailable and writes nothing when the browser denies localStorage', () => {
    denyLocalStorage();
    expect(loadYourLists()).toBeNull();
    expect(() => rememberList(aList(), instantAt(1))).not.toThrow();
  });

  it('is unavailable and writes nothing when the stored value is not JSON', () => {
    const corrupt = '{not json';
    localStorage.setItem(YOUR_LISTS_STORAGE_KEY, corrupt);
    expect(loadYourLists()).toBeNull();
    rememberList(aList(), instantAt(1));
    expect(stored()).toBe(corrupt);
  });

  it('is unavailable and writes nothing when the stored value is not an array', () => {
    store({ lists: [] });
    const before = stored();
    expect(loadYourLists()).toBeNull();
    rememberList(aList(), instantAt(1));
    expect(stored()).toBe(before);
  });

  const valid = aRememberedList();
  it.each([
    ['an entry that is not an object', 'list'],
    ['an ID that is not a UUID', aRememberedList({ id: 'list-1' })],
    ['a missing title', { id: aRememberedList().id, lastUsedAt: instantAt(0).toISOString() }],
    ['a title that is not text', { ...aRememberedList(), title: 1 }],
    ['a time that is not a date', aRememberedList({ lastUsedAt: 'yesterday' })],
    ['the same list twice', valid],
  ])('drops %s and keeps the valid entries', (_, bad) => {
    const good = aRememberedList();
    store([valid, bad, good]);
    expect(loadYourLists()).toEqual([valid, good]);
    const added = aList();
    rememberList(added, instantAt(1));
    expect(loadYourLists()?.map((entry) => entry.id)).toEqual([added.id, valid.id, good.id]);
  });

  it('keeps the most recent lists when more are stored than the limit', () => {
    const over = rememberedLists(MAX_REMEMBERED_LISTS + 1);
    store(over);
    expect(loadYourLists()).toEqual(over.slice(0, MAX_REMEMBERED_LISTS));
    const added = aList();
    rememberList(added, instantAt(1));
    expect(loadYourLists()?.map((entry) => entry.id)).toEqual([
      added.id,
      ...over.slice(0, MAX_REMEMBERED_LISTS - 1).map((entry) => entry.id),
    ]);
  });

  it('leaves no probe key behind', () => {
    loadYourLists();
    rememberList(aList(), instantAt(1));
    expect(Object.keys(localStorage)).toEqual([YOUR_LISTS_STORAGE_KEY]);
  });

  it('never calls the network (FR-028)', () => {
    const fetchMock = stubFetch(() => {
      throw new Error('no network expected');
    });
    rememberList(aList(), instantAt(1));
    loadYourLists();
    expect(fetchMock).not.toHaveBeenCalled();
    vi.unstubAllGlobals();
  });
});
