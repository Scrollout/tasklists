import { flushSync } from 'svelte';
import { vi } from 'vitest';

export type FetchHandler = (request: Request) => Response | Promise<Response>;

/** Replaces `fetch`; returns the mock so tests can inspect the requests. */
export function stubFetch(handler: FetchHandler) {
  const mock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) =>
    handler(input instanceof Request ? input : new Request(input, init)),
  );
  vi.stubGlobal('fetch', mock);
  return mock;
}

/** URLs that reached `fetch` while no test stub replaced it (spec 003 FR-012; research R11). */
const unstubbedCalls: string[] = [];

/**
 * Default `fetch` of every test (installed by `setup.ts`): records the call and rejects, so no
 * test reaches the network. The record is needed because the API client turns any thrown error
 * into a "network" result, which a test could pass on silently.
 */
export function installFetchGuard() {
  vi.stubGlobal('fetch', (input: RequestInfo | URL) => {
    unstubbedCalls.push(input instanceof Request ? input.url : String(input));
    return Promise.reject(new TypeError('fetch is not stubbed in this test'));
  });
}

/** The calls the guard recorded since the last clear. */
export function unstubbedFetchCalls(): readonly string[] {
  return [...unstubbedCalls];
}

export function clearUnstubbedFetchCalls() {
  unstubbedCalls.length = 0;
}

export function stubFetchNetworkFailure() {
  const mock = vi.fn(() => Promise.reject(new TypeError('Failed to fetch')));
  vi.stubGlobal('fetch', mock);
  return mock;
}

/** Text of the elements an input points to with `aria-describedby`. */
export function describedText(element: HTMLElement): string {
  const ids = (element.getAttribute('aria-describedby') ?? '').split(/\s+/).filter(Boolean);
  return ids.map((id) => document.getElementById(id)?.textContent ?? '').join(' ');
}

/** A `Storage` whose every method throws, as when the browser denies site data. */
export function throwingStorage(): Storage {
  const deny = () => {
    throw new DOMException('Site data is blocked', 'SecurityError');
  };
  return {
    get length() {
      return deny();
    },
    clear: deny,
    getItem: deny,
    key: deny,
    removeItem: deny,
    setItem: deny,
  };
}

/** Makes `globalThis.localStorage` itself throw on access; `vi.restoreAllMocks` undoes it. */
export function denyLocalStorage() {
  vi.spyOn(globalThis, 'localStorage', 'get').mockImplementation(() => {
    throw new DOMException('Site data is blocked', 'SecurityError');
  });
}

/** An in-memory `Storage`, so generated-input tests never touch browser storage (FR-012). */
export function memoryStorage(initial: Record<string, string> = {}): Storage {
  const items = new Map<string, string>(Object.entries(initial));
  return {
    get length() {
      return items.size;
    },
    clear: () => items.clear(),
    getItem: (key) => items.get(key) ?? null,
    key: (index) => [...items.keys()][index] ?? null,
    removeItem: (key) => void items.delete(key),
    setItem: (key, value) => void items.set(key, String(value)),
  };
}

/**
 * A `Storage` over `inner` whose `call`-th method call (counted from 1) throws, as when the
 * browser blocks storage or storage becomes full midway (spec 003 US2 #4).
 */
export function storageFailingAt(call: number, inner: Storage = memoryStorage()): Storage {
  let calls = 0;
  const step = () => {
    calls += 1;
    if (calls === call) throw new DOMException('Site data is blocked', 'SecurityError');
  };
  return {
    get length() {
      step();
      return inner.length;
    },
    clear: () => {
      step();
      inner.clear();
    },
    getItem: (key) => {
      step();
      return inner.getItem(key);
    },
    key: (index) => {
      step();
      return inner.key(index);
    },
    removeItem: (key) => {
      step();
      inner.removeItem(key);
    },
    setItem: (key, value) => {
      step();
      inner.setItem(key, value);
    },
  };
}

/**
 * Yields one macrotask, so promises a released reply starts (e.g. reading a response body)
 * settle, then applies Svelte's pending updates. A yield, not a timed wait (constitution
 * Principle III).
 */
export async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}
