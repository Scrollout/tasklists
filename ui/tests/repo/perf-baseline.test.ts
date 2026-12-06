// Gate 9 measures `main` and the pull request on the same runner (CI run 47635109421: the same
// commit failed with +3 ms, then with +90-110% on every timing, because the stored baseline came
// from another runner). `scripts/perf-baseline.sh` finds main's image; `just perf` measures both.
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/perf-baseline.sh');
const shaLength = 40;
const digestLength = 64;
const executable = 0o755;
const sha = 'a'.repeat(shaLength);

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

interface Stubs {
  /** Output of `gh run list`; empty: no successful main run. */
  runs: string;
  /** Does `docker pull` succeed? */
  pull: boolean;
}

function run(event: string, stubs: Stubs) {
  const dir = mkdtempSync(join(tmpdir(), 'perf-baseline-'));
  dirs.push(dir);
  const bin = join(dir, 'bin');
  const work = join(dir, 'work');
  spawnSync('mkdir', ['-p', bin, work]);
  // `gh run list` prints the stub JSON; `gh run download` creates the baseline file.
  const gh = `#!/usr/bin/env bash
if [[ "$2" == "list" ]]; then echo '${stubs.runs}'; exit 0; fi
if [[ "$2" == "download" ]]; then
  while [[ $# -gt 0 ]]; do [[ "$1" == "--dir" ]] && d="$2"; shift; done
  mkdir -p "$d" && echo '{}' > "$d/summary.json"; exit 0
fi
exit 1
`;
  const docker = `#!/usr/bin/env bash
echo "docker $*" >> "$STUB_LOG"
if [[ "$1" == "pull" ]]; then ${stubs.pull ? 'exit 0' : 'echo denied >&2; exit 1'}; fi
if [[ "$1" == "image" ]]; then echo "ghcr.io/acme/tasklists@sha256:${'b'.repeat(digestLength)}"; exit 0; fi
exit 1
`;
  writeFileSync(join(bin, 'gh'), gh);
  writeFileSync(join(bin, 'docker'), docker);
  chmodSync(join(bin, 'gh'), executable);
  chmodSync(join(bin, 'docker'), executable);
  const result = spawnSync('bash', [script], {
    cwd: work,
    encoding: 'utf8',
    env: {
      PATH: `${bin}:${process.env.PATH}`,
      GITHUB_REPOSITORY: 'Acme/Tasklists',
      EVENT_NAME: event,
      STUB_LOG: join(dir, 'docker.log'),
    },
  });
  const note = join(work, 'target/ci/perf-baseline.txt');
  return {
    ...result,
    note: existsSync(note) ? readFileSync(note, 'utf8') : '',
    fetched: existsSync(join(work, 'target/perf-baseline/summary.json')),
    dockerLog: existsSync(join(dir, 'docker.log'))
      ? readFileSync(join(dir, 'docker.log'), 'utf8')
      : '',
  };
}

const mainRun = JSON.stringify([{ databaseId: 42, headSha: sha }]);

describe('Gate 9 baseline: main measured on the same runner', () => {
  it('pull_request_pulls_the_image_of_the_last_successful_main_run_by_digest', () => {
    const result = run('pull_request', { runs: mainRun, pull: true });
    expect(result.status).toBe(0);
    expect(result.dockerLog).toContain(`docker pull --quiet ghcr.io/acme/tasklists:sha-${sha}`);
    expect(result.stdout).toBe(
      `PERF_BASELINE_IMAGE=ghcr.io/acme/tasklists@sha256:${'b'.repeat(digestLength)}\n`,
    );
    expect(result.note).toMatch(/measured on this runner/);
    expect(result.fetched).toBe(false);
  });

  it('unreadable_main_image_falls_back_to_the_stored_artifact_and_says_so', () => {
    const result = run('pull_request', { runs: mainRun, pull: false });
    expect(result.status).toBe(0);
    expect(result.stdout).toBe('');
    expect(result.fetched).toBe(true);
    expect(result.note).toMatch(/FALLBACK.*stored artifact.*run 42.*another runner/);
    expect(result.stderr).toMatch(/::warning::/);
  });

  it('no_successful_main_run_means_no_baseline', () => {
    const result = run('pull_request', { runs: '[]', pull: true });
    expect(result.status).toBe(0);
    expect(result.stdout).toBe('');
    expect(result.fetched).toBe(false);
    expect(result.note).toMatch(/no baseline/);
  });

  it('push_to_main_measures_alone_and_stores_the_baseline', () => {
    const result = run('push', { runs: mainRun, pull: true });
    expect(result.status).toBe(0);
    expect(result.stdout).toBe('');
    expect(result.dockerLog).toBe('');
    expect(result.note).toMatch(/stores the baseline/);
  });
});

describe('Gate 9 wiring', () => {
  const justfile = readFileSync(join(repo, 'justfile'), 'utf8');
  const workflow = parse(readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8')) as {
    jobs: Record<
      string,
      { steps: { name?: string; run?: string; env?: Record<string, string> }[] }
    >;
  };

  it('justfile_has_a_local_default_for_the_baseline_image_and_measures_it_first', () => {
    expect(justfile).toMatch(/^perf_baseline_image := env\("PERF_BASELINE_IMAGE", ""\)/m);
    expect(justfile).toMatch(/^perf-measure results="target\/perf":/m);
    expect(justfile).toMatch(
      /API_IMAGE="\{\{perf_baseline_image\}\}" just perf-measure target\/perf-baseline/,
    );
  });

  it('gate_9_resolves_the_baseline_image_before_just_perf_and_exports_it', () => {
    const steps = workflow.jobs.perf.steps;
    const resolve = steps.findIndex((s) => s.run?.includes('scripts/perf-baseline.sh'));
    const perf = steps.findIndex((s) => s.run?.includes('just perf'));
    expect(resolve).toBeGreaterThan(-1);
    expect(resolve).toBeLessThan(perf);
    expect(steps[resolve].run).toContain('>> "$GITHUB_ENV"');
    expect(steps.some((s) => s.name === 'Download the budget baseline from main')).toBe(false);
  });
});
