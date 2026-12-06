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
