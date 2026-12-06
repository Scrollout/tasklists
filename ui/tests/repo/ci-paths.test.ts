import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import picomatch from 'picomatch';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const repo = new URL('../../../', import.meta.url).pathname;
const read = (path: string) => readFileSync(join(repo, path), 'utf8');

type Filters = Record<string, string[]>;
const filters = parse(read('.github/ci-paths.yml')) as Filters;

interface Job {
  if?: string;
  needs?: string | string[];
  outputs?: Record<string, string>;
  steps?: { name?: string; run?: string; env?: Record<string, string> }[];
}
const jobs = (parse(read('.github/workflows/ci.yml')) as { jobs: Record<string, Job> }).jobs;

/**
 * `dorny/paths-filter` at the pinned commit (v4.0.3, `predicate-quantifier: every`): a filter
 * matches a file only if every pattern matches it (picomatch 2.3.x, `{ dot: true }`; 2.3.2 fixes CVE-2026-33671 and matches like the 2.3.1 the action bundles); the filter
 * is true if any changed file matches. Keep `picomatch` in `ui/package.json` in step with the
 * action's version.
 */
function filterResults(changed: string[]): Record<string, boolean> {
  const results: Record<string, boolean> = {};
  for (const [name, patterns] of Object.entries(filters)) {
    const matchers = patterns.map((pattern) => picomatch(pattern, { dot: true }));
    results[name] = changed.some((file) => matchers.every((matches) => matches(file)));
  }
  return results;
}

/** Runs `scripts/ci-decide.sh` the way the `Decide` step does; returns its `key=value` lines. */
function decide(event: string, changed: string[]): Record<string, string> {
  const results = filterResults(changed);
  const flag = (name: string) => String(results[name] ?? false);
  const run = spawnSync('bash', [join(repo, 'scripts/ci-decide.sh')], {
    env: {
      PATH: process.env.PATH ?? '',
      EVENT: event,
      CI_CHANGED: flag('ci'),
      CODE_CHANGED: flag('code'),
      PROOFS_CHANGED: flag('proofs'),
      FORMAL_CHANGED: flag('formal'),
    },
    encoding: 'utf8',
  });
  expect(run.status, run.stderr).toBe(0);
  return Object.fromEntries(
    run.stdout
      .split('\n')
      .filter((line) => /^[a-z]+=/.test(line))
      .map((line) => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]),
  );
}

const needsOf = (job: Job) => [job.needs ?? []].flat();

describe('Gate 10 in CI (spec US1 #1, #8; FR-012, FR-013, FR-018)', () => {
  it('us1_01_ci_runs_the_same_just_verify_command', () => {
    const steps = jobs.verify?.steps ?? [];
    expect(
      steps.some((step) => /^\s*\{?\s*just verify;?\s*\}?(\s|$|\|)/m.test(step.run ?? '')),
    ).toBe(true);
  });

  it('us1_08_docs_only_change_skips_gate_10', () => {
    const out = decide('pull_request', ['specs/002-proved-domain/spec.md', 'README.md']);
    expect(out.proofs).toBe('false');
    expect(out.heavy).toBe('false');
  });

  it('us1_08_rust_change_runs_gate_10', () => {
    const out = decide('pull_request', ['crates/domain/src/task.rs']);
    expect(out.proofs).toBe('true');
    for (const path of ['crates/domain/Cargo.toml', 'Cargo.lock', 'proofs/planted/a.patch']) {
      expect(decide('pull_request', [path]).proofs, path).toBe('true');
    }
  });

  it('us1_08_ci_or_justfile_change_and_push_to_main_run_gate_10', () => {
    expect(decide('pull_request', ['justfile']).proofs).toBe('true');
    expect(decide('pull_request', ['.github/workflows/ci.yml']).proofs).toBe('true');
    expect(decide('push', ['README.md']).proofs).toBe('true');
  });

  it('us1_08_gate_10_job_reads_the_proofs_output', () => {
    expect(jobs.verify?.if).toContain("needs.changes.outputs.proofs == 'true'");
    expect(jobs.changes?.outputs?.proofs).toContain('steps.decide.outputs.proofs');
    const decideStep = jobs.changes?.steps?.find((step) => step.name === 'Decide');
    expect(decideStep?.run).toContain('scripts/ci-decide.sh');
    expect(decideStep?.env?.PROOFS_CHANGED).toContain('steps.filter.outputs.proofs');
  });

  it('every other path-filtered gate job still reads the heavy output', () => {
    for (const name of ['test', 'repo', 'image', 'contract', 'e2e', 'perf']) {
      expect(jobs[name]?.if, name).toContain("needs.changes.outputs.heavy == 'true'");
    }
  });

  it('the required check waits for gate 10', () => {
    expect(needsOf(jobs['ci-ok'] ?? {})).toContain('verify');
  });
});

describe('Gate 4 only for formal-model changes (spec US4; FR-015, FR-016)', () => {
  const model = 'specs/001-tasklists-tracer/formal/Tasklists.tla';

  it('us4_01_rust_only_change_skips_gate_4_and_runs_gate_10', () => {
    const out = decide('pull_request', ['crates/domain/src/task.rs']);
    expect(out.formal).toBe('false');
    expect(out.proofs).toBe('true');
    expect(out.heavy).toBe('true');
  });

  it('us4_02_formal_model_change_runs_gate_4', () => {
    expect(decide('pull_request', [model]).formal).toBe('true');
    expect(decide('pull_request', ['specs/001-tasklists-tracer/formal/Tasklists.cfg']).formal).toBe(
      'true',
    );
  });

  it('us4_03_other_spec_text_and_docs_do_not_run_gate_4', () => {
    expect(decide('pull_request', ['specs/001-tasklists-tracer/spec.md']).formal).toBe('false');
    expect(decide('pull_request', ['README.md']).formal).toBe('false');
  });

  it('us4_04_ci_or_justfile_change_and_push_to_main_run_gate_4', () => {
    expect(decide('pull_request', ['.github/workflows/ci.yml']).formal).toBe('true');
    expect(decide('pull_request', ['justfile']).formal).toBe('true');
    expect(decide('push', ['README.md']).formal).toBe('true');
  });

  it('us4_05_gate_4_job_reads_the_formal_output_and_ci_ok_allows_its_skip', () => {
    expect(jobs.tlc?.if).toContain("needs.changes.outputs.formal == 'true'");
    expect(jobs.changes?.outputs?.formal).toContain('steps.decide.outputs.formal');
    const decideStep = jobs.changes?.steps?.find((step) => step.name === 'Decide');
    expect(decideStep?.env?.FORMAL_CHANGED).toContain('steps.filter.outputs.formal');
    const gate = jobs['ci-ok']?.steps?.find((step) => step.run?.includes('gate 4 tlc'));
    expect(gate?.env?.PATHS_FORMAL).toContain('needs.changes.outputs.formal');
    expect(gate?.run).toMatch(/check "gate 4 tlc" "\$RESULT_TLC" "\$skip_formal_ok"/);
  });
});
