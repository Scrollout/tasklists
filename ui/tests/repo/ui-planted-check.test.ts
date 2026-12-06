import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

// The UI check command of the planted-bug runner (spec 003 US1 #13, FR-014;
// contracts/ui-planted-bugs.md): exit 1 = bug caught, 0 = bug missed, 2 = could not run.
const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/ui-planted-check.sh');

/** One Vitest run in a fresh worktree takes several seconds. */
const RUN_TIMEOUT_MS = 120_000;
const CAUGHT = 1;
const MISSED = 0;
const COULD_NOT_RUN = 2;

const PROBE_TEST = 'planted-probe.test.ts';
const PROBE_EXPECTED = 'probe value';
const probeSource = (value: string) => `export const probe = (): string => '${value}';\n`;
const probeTest = `import { expect, it } from 'vitest';
import { probe } from '../src/lib/planted-probe';

it('probe returns its value', () => {
  expect(probe()).toBe('${PROBE_EXPECTED}');
});
`;

const worktrees: string[] = [];
afterEach(() => {
  for (const dir of worktrees.splice(0)) {
    spawnSync('git', ['worktree', 'remove', '--force', dir], { cwd: repo });
    rmSync(dir, { recursive: true, force: true });
  }
  spawnSync('git', ['worktree', 'prune'], { cwd: repo });
});

/** A worktree of HEAD holding the probe test and a probe source that returns `value`. */
function worktreeWithProbe(value: string): string {
  const dir = mkdtempSync(join(tmpdir(), 'ui-planted-'));
  worktrees.push(dir);
  const added = spawnSync('git', ['worktree', 'add', '--detach', '--quiet', dir, 'HEAD'], {
    cwd: repo,
    encoding: 'utf8',
  });
  expect(added.status, added.stderr).toBe(0);
  mkdirSync(join(dir, 'ui/src/lib'), { recursive: true });
  writeFileSync(join(dir, 'ui/src/lib/planted-probe.ts'), probeSource(value));
  writeFileSync(join(dir, 'ui/tests', PROBE_TEST), probeTest);
  return dir;
}

function check(worktree: string, testFile: string) {
  return spawnSync('bash', [script, testFile], { cwd: worktree, encoding: 'utf8' });
}

describe('UI planted-bug check (spec 003 US1 #13, FR-014)', () => {
  it(
    'us1_13_caught_bug_exits_1',
    () => {
      const result = check(worktreeWithProbe('broken'), PROBE_TEST);
      expect(result.status, result.stderr).toBe(CAUGHT);
      expect(result.stdout.split('\n')[0]).toContain('probe returns its value');
    },
    RUN_TIMEOUT_MS,
  );

  it(
    'us1_13_missed_bug_exits_0',
    () => {
      const result = check(worktreeWithProbe(PROBE_EXPECTED), PROBE_TEST);
      expect(result.status, result.stderr).toBe(MISSED);
    },
    RUN_TIMEOUT_MS,
  );

  it(
    'us1_13_missing_test_file_exits_2',
    () => {
      const result = check(worktreeWithProbe(PROBE_EXPECTED), 'no-such.test.ts');
      expect(result.status, result.stderr).toBe(COULD_NOT_RUN);
    },
    RUN_TIMEOUT_MS,
  );
});
