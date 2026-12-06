// `scripts/compare-budgets.sh` (constitution VII): a regression over 10% against `main` fails CI,
// except a latency change under 1 ms, which is measurement noise (v3.5.0, CI run 47629767789).
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/compare-budgets.sh');

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

type Metrics = Record<string, number>;

function summary(metrics: Metrics): string {
  const entries: [string, { value: number; better: string }][] = Object.entries(metrics).map(
    ([name, value]) => [name, { value, better: 'lower' }],
  );
  return JSON.stringify({ metrics: Object.fromEntries(entries) });
}

function compare(main: Metrics, now: Metrics) {
  const dir = mkdtempSync(join(tmpdir(), 'budgets-'));
  dirs.push(dir);
  writeFileSync(join(dir, 'main.json'), summary(main));
  writeFileSync(join(dir, 'now.json'), summary(now));
  return spawnSync('bash', [script, join(dir, 'now.json'), join(dir, 'main.json')], {
    encoding: 'utf8',
  });
}

describe('Budget comparison against main (constitution VII)', () => {
  it('latency_change_under_1_ms_is_noise_and_passes', () => {
    // The values of run 47629767789: +0.46 ms p95, +1.14 ms p99 would still fail (see below).
    const result = compare({ budgets_p95_ms: 0.949833 }, { budgets_p95_ms: 1.41342465 });
    expect(result.stdout).toMatch(/^noise\tbudgets_p95_ms\t/m);
    expect(result.status).toBe(0);
  });

  it('latency_regression_of_1_ms_or_more_over_10_percent_fails', () => {
    const result = compare({ budgets_p99_ms: 1.509266 }, { budgets_p99_ms: 2.649343780000001 });
    expect(result.stdout).toMatch(/^REGRESSION\tbudgets_p99_ms\t/m);
    expect(result.status).not.toBe(0);
  });

  it('non_latency_regression_over_10_percent_still_fails', () => {
    const result = compare({ rss_idle_bytes: 10_000_000 }, { rss_idle_bytes: 11_500_000 });
    expect(result.stdout).toMatch(/^REGRESSION\trss_idle_bytes\t/m);
    expect(result.status).not.toBe(0);
  });

  it('change_within_10_percent_passes', () => {
    const result = compare({ rss_idle_bytes: 10_000_000 }, { rss_idle_bytes: 10_500_000 });
    expect(result.stdout).toMatch(/^ok\trss_idle_bytes\t/m);
    expect(result.status).toBe(0);
  });
});
