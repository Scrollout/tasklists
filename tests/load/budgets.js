// Constitution VII resource budgets for the API (api-test: 1 vCPU):
//   - 500 req/s mixed read/write: p95 ≤ 25 ms, p99 ≤ 100 ms
//   - RSS from /metrics: ≤ 30 MiB idle, ≤ 64 MiB under load
//   - start → ready ≤ 1 s, measured by `just perf` (scripts/measure-start-ready.sh) right before
//     this script and passed in START_READY_MS
// Runs first in `just perf`, on a freshly started API, so the idle RSS is really idle.
// A warm-up at the same rate runs first and is not measured: on a shared CI runner the first
// seconds can be slow (e.g. images still unpacking), and one slow start fails a 25 ms p95.
import { check } from 'k6';
import exec from 'k6/execution';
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
const LOAD_SECONDS = 30;
const LOAD_DURATION = `${LOAD_SECONDS}s`;
/** Unmeasured load before the measured one; budgets apply to the `load` scenario only. */
const WARMUP_SECONDS = 10;
const WARMUP_DURATION = `${WARMUP_SECONDS}s`;
/** Share of reads in the mixed load; the rest add tasks. */
const READ_SHARE = 0.8;
/** Every WRITE_PERIOD-th iteration adds a task, so the write count is fixed, not random. */
const WRITE_PERIOD = Math.round(1 / (1 - READ_SHARE));
/** Lists read and written during the load, each seeded with some tasks. */
const LISTS = 50;
const SEEDED_TASKS_PER_LIST = 10;
/**
 * The most tasks a list holds (FR-023), read from the API contract that the Rust test
 * `limits_match_openapi` ties to the domain constant. compose.yaml mounts openapi/ at /openapi.
 */
const OPENAPI_SPEC = open('/openapi/openapi.yaml');
const MAX_TASKS_PER_LIST = Number(/tasks:\s*\n\s*type: array[\s\S]*?maxItems: (\d+)/.exec(OPENAPI_SPEC)?.[1]);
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
    warmup: {
      executor: 'constant-arrival-rate',
      rate: REQUESTS_PER_SECOND,
      timeUnit: '1s',
      duration: WARMUP_DURATION,
      preAllocatedVUs: PRE_ALLOCATED_VUS,
      maxVUs: MAX_VUS,
      exec: 'mixed',
    },
    load: {
      executor: 'constant-arrival-rate',
      rate: REQUESTS_PER_SECOND,
      timeUnit: '1s',
      startTime: WARMUP_DURATION,
      duration: LOAD_DURATION,
      preAllocatedVUs: PRE_ALLOCATED_VUS,
      maxVUs: MAX_VUS,
      exec: 'mixed',
    },
    memory: {
      executor: 'constant-arrival-rate',
      rate: 1,
      timeUnit: '1s',
      startTime: WARMUP_DURATION,
      duration: LOAD_DURATION,
      preAllocatedVUs: 1,
      exec: 'sampleMemory',
    },
  },
  thresholds: {
    'http_req_duration{scenario:load}': [`p(95)<=${P95_BUDGET_MS}`, `p(99)<=${P99_BUDGET_MS}`],
    'checks{scenario:load}': ['rate==1'],
    'dropped_iterations{scenario:load}': ['count==0'],
    rss_idle_bytes: [`max<=${IDLE_RSS_BUDGET_BYTES}`],
    rss_load_bytes: [`max<=${LOAD_RSS_BUDGET_BYTES}`],
    start_ready_ms: [`max<=${START_READY_BUDGET_MS}`],
  },
};

export function setup() {
  // Each scenario writes round-robin over the lists, so no list can reach its limit (list-full).
  const writesPerList = (seconds) =>
    Math.ceil((Math.ceil((REQUESTS_PER_SECOND * seconds) / WRITE_PERIOD) + 1) / LISTS);
  const tasksPerList =
    SEEDED_TASKS_PER_LIST + writesPerList(WARMUP_SECONDS) + writesPerList(LOAD_SECONDS);
  if (Number.isNaN(MAX_TASKS_PER_LIST) || tasksPerList > MAX_TASKS_PER_LIST) {
    throw new Error(`load adds up to ${tasksPerList} tasks per list; the limit is ${MAX_TASKS_PER_LIST}`);
  }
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
  const iteration = exec.scenario.iterationInTest;
  if (iteration % WRITE_PERIOD === WRITE_PERIOD - 1) {
    const listId = data.lists[Math.floor(iteration / WRITE_PERIOD) % data.lists.length];
    check(addTask(listId, randomAddress()), { 'task added': (r) => r.status === HTTP_CREATED });
  } else {
    const listId = data.lists[Math.floor(Math.random() * data.lists.length)];
    check(getList(listId), { 'list read': (r) => r.status === HTTP_OK });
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
