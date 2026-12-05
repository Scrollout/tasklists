// SC-003: when 50 users, each on a different network address, add one task each to the same
// empty list within the same second, the list shows exactly 50 new tasks, none missing or
// duplicated, in 100 of 100 repeated trials.
import http from 'k6/http';
import { check } from 'k6';
import { Rate, Trend } from 'k6/metrics';
import {
  HTTP_CREATED,
  HTTP_OK,
  addTaskRequest,
  address,
  createList,
  getList,
  randomOctet,
  resultsSummary,
} from './lib/api.js';

/** Users adding at once, each on its own network address. */
const USERS = 50;
/** Repeated trials, each on a new empty list. */
const TRIALS = 100;
/** All adds of a trial are sent within this many milliseconds. */
const SAME_SECOND_MS = 1000;

/** Addresses: 172.<16 + salt % 16>.<trial>.<user>; user 0 creates the trial's list. */
const PRIVATE_PREFIX = 172;
const PRIVATE_SECOND_OCTET_BASE = 16;
const PRIVATE_SECOND_OCTET_SPAN = 16;

const exactTrials = new Rate('sc003_exact_trials');
const batchDuration = new Trend('sc003_batch_ms', true);

export const options = {
  scenarios: {
    sc003: { executor: 'per-vu-iterations', vus: 1, iterations: TRIALS, maxDuration: '10m' },
  },
  // Send all adds of a trial in parallel, not 6 at a time.
  batchPerHost: USERS,
  thresholds: {
    sc003_exact_trials: ['rate==1'],
    sc003_batch_ms: [`max<${SAME_SECOND_MS}`],
    checks: ['rate==1'],
  },
};

export function setup() {
  const second = PRIVATE_SECOND_OCTET_BASE + (randomOctet() % PRIVATE_SECOND_OCTET_SPAN);
  return { second };
}

export default function sc003(data) {
  const trial = __ITER;
  const from = (user) => address(PRIVATE_PREFIX, data.second, trial, user);
  const listId = createList(from(0));

  const requests = [];
  for (let user = 1; user <= USERS; user += 1) {
    const { method, url, body, params } = addTaskRequest(listId, from(user));
    requests.push([method, url, body, params]);
  }
  const started = Date.now();
  const responses = http.batch(requests);
  batchDuration.add(Date.now() - started);
  const allCreated = responses.every((r) => r.status === HTTP_CREATED);
  check(allCreated, { 'every add created': (ok) => ok });

  const read = getList(listId);
  check(read, { 'list read': (r) => r.status === HTTP_OK });
  const tasks = read.json('tasks') || [];
  const ids = new Set(tasks.map((task) => task.id));
  const positions = tasks.map((task) => task.position).sort((a, b) => a - b);
  const added = new Set(responses.map((r) => r.json('id')));
  const exact =
    tasks.length === USERS &&
    ids.size === USERS &&
    positions.every((position, index) => position === index + 1) &&
    [...added].every((id) => ids.has(id));
  exactTrials.add(exact);
  check(exact, { '50 tasks, none missing or duplicated': (ok) => ok });
}

export function handleSummary(data) {
  return resultsSummary(data, {
    sc003_batch_p95_ms: { metric: 'sc003_batch_ms', stat: 'p(95)', better: 'lower' },
  });
}
