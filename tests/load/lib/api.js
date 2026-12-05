// Shared k6 helpers for the load tests in tests/load/ (run by `just perf`, perf profile).
// Every write carries a fresh Idempotency-Key and an X-Forwarded-For address: api-test trusts
// that header (RATE_LIMIT_CLIENT_IP_HEADER), so each simulated user has its own rate limit.
import http from 'k6/http';
import { check } from 'k6';

export const BASE_URL = __ENV.BASE_URL || 'http://api-test:8080';
export const METRICS_URL = __ENV.METRICS_URL || 'http://api-test:9090';
export const API = `${BASE_URL}/api/v1`;

export const HTTP_OK = 200;
export const HTTP_CREATED = 201;

/** Characters of a random UUID appended to titles. */
const TITLE_SUFFIX_LENGTH = 8;
/** Upper bound of a random address octet (exclusive). */
const OCTET_LIMIT = 256;

/** A random octet; used as a per-run salt so reruns within a rate-limit window do not collide. */
export function randomOctet() {
  return Math.floor(Math.random() * OCTET_LIMIT);
}

/** A dotted IPv4 address from four octets. */
export function address(a, b, c, d) {
  return [a, b, c, d].join('.');
}

/** A unique, valid title: `prefix` and a random suffix. */
export function title(prefix) {
  return `${prefix} ${crypto.randomUUID().slice(0, TITLE_SUFFIX_LENGTH)}`;
}

/** Parameters for one write from `from`, tagged with `name`. */
export function writeParams(from, name) {
  return {
    headers: {
      'Content-Type': 'application/json',
      'Idempotency-Key': crypto.randomUUID(),
      'X-Forwarded-For': from,
    },
    tags: { name },
  };
}

/** Creates a list from `from` and returns its ID (fails the check on any other status). */
export function createList(from) {
  const response = http.post(
    `${API}/lists`,
    JSON.stringify({ title: title('load list') }),
    writeParams(from, 'createList'),
  );
  check(response, { 'list created': (r) => r.status === HTTP_CREATED });
  return response.json('id');
}

/** The request for adding a task to `listId` from `from`, for `http.post` or `http.batch`. */
export function addTaskRequest(listId, from) {
  return {
    method: 'POST',
    url: `${API}/lists/${listId}/tasks`,
    body: JSON.stringify({ title: title('load task') }),
    params: writeParams(from, 'addTask'),
  };
}

/** Adds a task to `listId` from `from`; returns the response. */
export function addTask(listId, from) {
  const request = addTaskRequest(listId, from);
  return http.post(request.url, request.body, request.params);
}

/** Reads the list `listId`; returns the response. */
export function getList(listId) {
  return http.get(`${API}/lists/${listId}`, { tags: { name: 'getList' } });
}

/**
 * `process_resident_memory_bytes` from `/metrics` on the internal metrics listener (the public
 * port answers 404), or `NaN` if it is missing.
 */
export function residentMemoryBytes() {
  const response = http.get(`${METRICS_URL}/metrics`, { tags: { name: 'metrics' } });
  const line = response.body
    .split('\n')
    .find((text) => text.startsWith('process_resident_memory_bytes '));
  return line === undefined ? Number.NaN : Number(line.split(' ')[1]);
}

/**
 * `handleSummary` output: the measured values in `measures`, each `{ metric, stat, better }`,
 * plus every threshold's result, as one JSON document on stdout. `just perf` stores it in
 * target/perf/, merges it into summary.json, and compares that with the `main` baseline
 * (scripts/compare-budgets.sh).
 */
export function resultsSummary(data, measures) {
  const values = {};
  for (const [key, { metric, stat, better }] of Object.entries(measures)) {
    const found = data.metrics[metric];
    values[key] = { value: found ? found.values[stat] : null, better };
  }
  const thresholds = {};
  for (const [name, metric] of Object.entries(data.metrics)) {
    for (const [rule, result] of Object.entries(metric.thresholds || {})) {
      thresholds[`${name}: ${rule}`] = result.ok;
    }
  }
  return { stdout: `${JSON.stringify({ metrics: values, thresholds }, null, 2)}\n` };
}
