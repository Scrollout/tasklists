// SC-002: 95% of task additions appear in the list within 1 second of submitting, while 50
// users, each on a different network address, add one task every 2 seconds.
// Each user adds to their own list (50 × 30 adds would overflow one 100-task list) and stays
// within the per-address limit: 30 adds in 60 seconds.
import { check, sleep } from 'k6';
import { Trend } from 'k6/metrics';
import {
  HTTP_CREATED,
  HTTP_OK,
  addTask,
  address,
  createList,
  getList,
  randomOctet,
  resultsSummary,
} from './lib/api.js';

/** Simulated users, each on its own network address. */
const USERS = 50;
/** Seconds between one user's adds. */
const ADD_INTERVAL_SECONDS = 2;
/** Adds per user: one per interval for one 60-second rate-limit window. */
const ADDS_PER_USER = 30;
/** A task must be visible this many milliseconds after its add is submitted. */
const VISIBLE_WITHIN_MS = 1000;
const MS_PER_SECOND = 1000;

/** Address ranges: 10.<salt>.1.<n> creates the lists, 10.<salt>.2.<n> is user n. */
const PRIVATE_PREFIX = 10;
const SETUP_SUBNET = 1;
const USER_SUBNET = 2;

const addVisible = new Trend('add_visible_ms', true);

export const options = {
  scenarios: {
    sc002: {
      executor: 'per-vu-iterations',
      vus: USERS,
      iterations: ADDS_PER_USER,
      maxDuration: '3m',
    },
  },
  thresholds: {
    add_visible_ms: [`p(95)<=${VISIBLE_WITHIN_MS}`],
    checks: ['rate==1'],
  },
};

export function setup() {
  const salt = randomOctet();
  const lists = [];
  for (let user = 1; user <= USERS; user += 1) {
    lists.push(createList(address(PRIVATE_PREFIX, salt, SETUP_SUBNET, user)));
  }
  return { salt, lists };
}

export default function sc002(data) {
  const user = __VU;
  const from = address(PRIVATE_PREFIX, data.salt, USER_SUBNET, user);
  const listId = data.lists[user - 1];
  const started = Date.now();
  const added = addTask(listId, from);
  const ok = check(added, { 'task added': (r) => r.status === HTTP_CREATED });
  if (ok) {
    const taskId = added.json('id');
    const read = getList(listId);
    check(read, {
      'list read': (r) => r.status === HTTP_OK,
      'task in list': (r) => r.json('tasks').some((task) => task.id === taskId),
    });
    addVisible.add(Date.now() - started);
  }
  const elapsed = (Date.now() - started) / MS_PER_SECOND;
  sleep(Math.max(0, ADD_INTERVAL_SECONDS - elapsed));
}

export function handleSummary(data) {
  return resultsSummary(data, {
    sc002_add_visible_p95_ms: { metric: 'add_visible_ms', stat: 'p(95)', better: 'lower' },
  });
}
