import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

// The result check of the sharded mutation run over api and repository (spec 004 SC-002,
// SC-004; quickstart Q3; tasks T045): `just mutants-api-repo-check`.
const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/check-mutants-api-repo.sh');

const TARGETED = 'crates/repository/src/sweeper.rs:64:20: replace < with > in sweep_expired';
const OTHER = 'crates/api/src/config.rs:126:9: replace Config::variables with vec![]';
const START_FAILED =
  'panicked at crates/testkit/src/containers/mod.rs:184:13:\nthe test container did not start';

/** Shard counts the results folders below hold. */
const ONE_SHARD = 1;
const TWO_SHARDS = 2;

interface Shard {
  caught?: string[];
  missed?: string[];
  timeout?: string[];
  finished?: boolean;
  log?: string;
}

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

/** A results folder as `just mutants-api-repo` writes it: `<k>/mutants.out/` per shard. */
function results(shards: Shard[]): string {
  const dir = mkdtempSync(join(tmpdir(), 'mutants-check-'));
  dirs.push(dir);
  shards.forEach((shard, k) => {
    const out = join(dir, String(k), 'mutants.out');
    mkdirSync(join(out, 'log'), { recursive: true });
    const { caught = [], missed = [], timeout = [], finished = true, log = 'ok' } = shard;
    writeFileSync(
      join(out, 'outcomes.json'),
      JSON.stringify({
        total_mutants: caught.length + missed.length + timeout.length,
        caught: caught.length,
        missed: missed.length,
        timeout: timeout.length,
        unviable: 0,
        end_time: finished ? '2026-12-07T21:00:00Z' : null,
      }),
    );
    for (const [name, lines] of Object.entries({ caught, missed, timeout })) {
      writeFileSync(join(out, `${name}.txt`), lines.map((line) => `${line}\n`).join(''));
    }
    writeFileSync(join(out, 'unviable.txt'), '');
    writeFileSync(join(out, 'log', 'one.log'), log);
  });
  return dir;
}

function check(dir: string, shards: number, env: NodeJS.ProcessEnv = {}) {
  return spawnSync('bash', [script, dir, String(shards)], {
    encoding: 'utf8',
    env: { ...process.env, GITHUB_STEP_SUMMARY: '', ...env },
  });
}

/** Runs the check with a job summary file, as GitHub Actions sets it; returns the summary. */
function summaryOf(dir: string, shards: number): string {
  const summary = join(dir, 'summary.md');
  writeFileSync(summary, '');
  check(dir, shards, { GITHUB_STEP_SUMMARY: summary });
  return readFileSync(summary, 'utf8');
}

describe('Mutation run check over api and repository (spec 004 SC-002, SC-004)', () => {
  it('targeted_mutants_caught_passes_and_lists_other_missed', () => {
    const run = check(results([{ caught: [TARGETED] }, { missed: [OTHER] }]), TWO_SHARDS);
    expect(run.status, run.stderr).toBe(0);
    expect(run.stdout).toContain(OTHER);
  });

  it('a_missed_targeted_mutant_fails', () => {
    const run = check(results([{ missed: [TARGETED] }, { caught: [OTHER] }]), TWO_SHARDS);
    expect(run.status).toBe(1);
    expect(run.stderr).toContain(TARGETED);
  });

  it('a_timed_out_targeted_mutant_fails', () => {
    const run = check(results([{ timeout: [TARGETED] }]), ONE_SHARD);
    expect(run.status).toBe(1);
    expect(run.stderr).toContain(TARGETED);
  });

  it('a_missing_or_unfinished_shard_fails', () => {
    const missing = check(results([{ caught: [TARGETED] }]), TWO_SHARDS);
    expect(missing.status).toBe(1);
    expect(missing.stderr).toContain('shard 1');
    const unfinished = check(results([{ caught: [TARGETED], finished: false }]), ONE_SHARD);
    expect(unfinished.status).toBe(1);
    expect(unfinished.stderr).toContain('shard 0');
  });

  it('a_test_container_start_failure_fails', () => {
    const run = check(results([{ caught: [TARGETED], log: START_FAILED }]), ONE_SHARD);
    expect(run.status).toBe(1);
    expect(run.stderr).toContain('the test container did not start');
  });

  it('no_targeted_mutant_tested_fails', () => {
    const run = check(results([{ caught: [OTHER] }]), ONE_SHARD);
    expect(run.status).toBe(1);
    expect(run.stderr).toContain('no mutant of the targeted files');
  });

  it('the_job_summary_shows_totals_results_and_missed_mutants', () => {
    const passed = summaryOf(results([{ caught: [TARGETED] }, { missed: [OTHER] }]), TWO_SHARDS);
    expect(passed).toContain('| 1 | 1 | 0 | 0 |');
    expect(passed).toContain('SC-002 (no test container start failure): pass');
    expect(passed).toContain('SC-004 (targeted files: 0 missed, 0 timed out): pass');
    expect(passed).toContain(OTHER);
    const failed = summaryOf(results([{ missed: [TARGETED], log: START_FAILED }]), ONE_SHARD);
    expect(failed).toContain('SC-002 (no test container start failure): fail');
    expect(failed).toContain('SC-004 (targeted files: 0 missed, 0 timed out): fail');
    expect(failed).toContain(TARGETED);
  });

  it('no_summary_file_writes_no_summary', () => {
    const run = check(results([{ caught: [TARGETED] }]), ONE_SHARD);
    expect(run.status, run.stderr).toBe(0);
  });
});
