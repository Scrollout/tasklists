import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

// The documentation check command of the planted-bug runner (spec 006 US4, FR-019;
// contracts/docs-check.md): exit 1 = fault caught, 0 = fault missed, 2 = could not run.
const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/docs-planted-check.sh');
// Build output stays in target/, never in /tmp (tasks.md path conventions).
const worktreeParent = join(repo, 'target/docs-planted-test');

/** One run in a fresh worktree: the validator, the graph view, and Vitest. */
const RUN_TIMEOUT_MS = 300_000;
const CAUGHT = 1;
const MISSED = 0;
const COULD_NOT_RUN = 2;

const concept = 'docs/architecture/sections/01-introduction-and-goals.md';
const validator = '.claude/skills/okf-generate/scripts/validate.py';

const worktrees: string[] = [];
afterEach(() => {
  for (const dir of worktrees.splice(0)) {
    spawnSync('git', ['worktree', 'remove', '--force', dir], { cwd: repo });
    rmSync(dir, { recursive: true, force: true });
  }
  spawnSync('git', ['worktree', 'prune'], { cwd: repo });
});

/** A linked worktree of HEAD. */
function worktree(): string {
  mkdirSync(worktreeParent, { recursive: true });
  const dir = mkdtempSync(join(worktreeParent, 'wt-'));
  worktrees.push(dir);
  const added = spawnSync('git', ['worktree', 'add', '--detach', '--quiet', dir, 'HEAD'], {
    cwd: repo,
    encoding: 'utf8',
  });
  expect(added.status, added.stderr).toBe(0);
  return dir;
}

function check(dir: string) {
  return spawnSync('bash', [script], { cwd: dir, encoding: 'utf8' });
}

describe('Documentation planted-fault check (spec 006 US4, FR-019)', () => {
  it(
    'us4_planted_check_no_fault_exits_0',
    () => {
      const result = check(worktree());
      expect(result.status, result.stdout + result.stderr).toBe(MISSED);
    },
    RUN_TIMEOUT_MS,
  );

  it(
    'us4_planted_check_concept_without_type_exits_1',
    () => {
      const dir = worktree();
      const path = join(dir, concept);
      writeFileSync(path, readFileSync(path, 'utf8').replace(/^type: .*\n/m, ''));
      const result = check(dir);
      expect(result.status, result.stdout + result.stderr).toBe(CAUGHT);
      expect(result.stdout.split('\n')[0]).toContain('W120');
    },
    RUN_TIMEOUT_MS,
  );

  it(
    'us4_planted_check_missing_validator_exits_2',
    () => {
      const dir = worktree();
      rmSync(join(dir, validator));
      const result = check(dir);
      expect(result.status, result.stdout + result.stderr).toBe(COULD_NOT_RUN);
    },
    RUN_TIMEOUT_MS,
  );
});
