// Constitution VII resource budgets for the API (api-test: 1 vCPU):
//   - 500 req/s mixed read/write: p95 ≤ 25 ms, p99 ≤ 100 ms
//   - RSS from /metrics: ≤ 30 MiB idle, ≤ 64 MiB under load
//   - start → ready ≤ 1 s, measured by `just perf` (scripts/measure-start-ready.sh) right before
//     this script and passed in START_READY_MS
// Runs first in `just perf`, on a freshly started API, so the idle RSS is really idle.
import { check } from 'k6';
import { Trend } from 'k6/metrics';
import {
  HTTP_CREATED,
  HTTP_OK,
  addTask,
  createList,
  getList,
  residentMemoryBytes,
  resultsSummary,
} from './lib/api.js';

const REQUESTS_PER_SECOND = 500;
const LOAD_DURATION = '30s';
/** Share of reads in the mixed load; the rest add tasks. */
const READ_SHARE = 0.8;
/** Lists read and written during the load, each seeded with some tasks. */
const LISTS = 50;
const SEEDED_TASKS_PER_LIST = 10;
/** Pre-allocated and maximum VUs for the constant arrival rate. */
const PRE_ALLOCATED_VUS = 100;
const MAX_VUS = 300;

const P95_BUDGET_MS = 25;
const P99_BUDGET_MS = 100;
const MIB = 1024 * 1024;
const IDLE_RSS_BUDGET_BYTES = 30 * MIB;
const LOAD_RSS_BUDGET_BYTES = 64 * MIB;
const START_READY_BUDGET_MS = 1000;

/** Each write comes from a random 192.168.x.y address, so no address reaches the limit. */
const OCTET_LIMIT = 256;
const randomAddress = () =>
  ['192', '168', Math.floor(Math.random() * OCTET_LIMIT), Math.floor(Math.random() * OCTET_LIMIT)].join('.');

const rssIdle = new Trend('rss_idle_bytes');
const rssLoad = new Trend('rss_load_bytes');
const startReady = new Trend('start_ready_ms', true);

export const options = {
  summaryTrendStats: ['avg', 'min', 'med', 'max', 'p(90)', 'p(95)', 'p(99)'],
  scenarios: {
    load: {
      executor: 'constant-arrival-rate',
      rate: REQUESTS_PER_SECOND,
      timeUnit: '1s',
      duration: LOAD_DURATION,
      preAllocatedVUs: PRE_ALLOCATED_VUS,
      maxVUs: MAX_VUS,
      exec: 'mixed',
    },
    memory: {
      executor: 'constant-arrival-rate',
      rate: 1,
      timeUnit: '1s',
      duration: LOAD_DURATION,
      preAllocatedVUs: 1,
      exec: 'sampleMemory',
    },
  },
  thresholds: {
    'http_req_duration{scenario:load}': [`p(95)<=${P95_BUDGET_MS}`, `p(99)<=${P99_BUDGET_MS}`],
    'checks{scenario:load}': ['rate==1'],
    dropped_iterations: ['count==0'],
    rss_idle_bytes: [`max<=${IDLE_RSS_BUDGET_BYTES}`],
    rss_load_bytes: [`max<=${LOAD_RSS_BUDGET_BYTES}`],
    start_ready_ms: [`max<=${START_READY_BUDGET_MS}`],
  },
};

export function setup() {
  rssIdle.add(residentMemoryBytes());
  startReady.add(Number(__ENV.START_READY_MS));
  const lists = [];
  for (let i = 0; i < LISTS; i += 1) {
    const listId = createList(randomAddress());
    for (let t = 0; t < SEEDED_TASKS_PER_LIST; t += 1) addTask(listId, randomAddress());
    lists.push(listId);
  }
  return { lists };
}

export function mixed(data) {
  const listId = data.lists[Math.floor(Math.random() * data.lists.length)];
  if (Math.random() < READ_SHARE) {
    check(getList(listId), { 'list read': (r) => r.status === HTTP_OK });
  } else {
    check(addTask(listId, randomAddress()), { 'task added': (r) => r.status === HTTP_CREATED });
  }
}

export function sampleMemory() {
  rssLoad.add(residentMemoryBytes());
}

export function handleSummary(data) {
  return resultsSummary(data, {
    budgets_p95_ms: { metric: 'http_req_duration{scenario:load}', stat: 'p(95)', better: 'lower' },
    budgets_p99_ms: { metric: 'http_req_duration{scenario:load}', stat: 'p(99)', better: 'lower' },
    rss_idle_bytes: { metric: 'rss_idle_bytes', stat: 'max', better: 'lower' },
    rss_load_bytes: { metric: 'rss_load_bytes', stat: 'max', better: 'lower' },
    start_ready_ms: { metric: 'start_ready_ms', stat: 'max', better: 'lower' },
  });
}
