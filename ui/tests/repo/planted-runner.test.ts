import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/check-planted-bugs.sh');
const header = '# PR-9 · Probe::rule · 001 FR-000: probe bug';

// A patch that adds one new file: applies on any tree.
const applying = `${header}
diff --git a/planted-probe.txt b/planted-probe.txt
new file mode 100644
--- /dev/null
+++ b/planted-probe.txt
@@ -0,0 +1 @@
+planted
`;
// A patch against a file that does not exist: never applies.
const stale = `${header}
diff --git a/planted-missing.txt b/planted-missing.txt
--- a/planted-missing.txt
+++ b/planted-missing.txt
@@ -1 +1 @@
-old
+new
`;

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function plantedDir(name: string, patch: string): string {
  const dir = mkdtempSync(join(tmpdir(), 'planted-'));
  dirs.push(dir);
  writeFileSync(join(dir, name), patch);
  return dir;
}

function run(dir: string, proofCmd: string) {
  const worktreesBefore = git(['worktree', 'list']);
  const result = spawnSync('bash', [script], {
    cwd: repo,
    env: { ...process.env, PLANTED_DIR: dir, PROOF_CMD: proofCmd },
    encoding: 'utf8',
  });
  // The temporary worktree is gone, whatever the outcome.
  expect(git(['worktree', 'list'])).toBe(worktreesBefore);
  const leftovers = existsSync(join(repo, 'target/planted'))
    ? readdirSync(join(repo, 'target/planted'))
    : [];
  expect(leftovers).toEqual([]);
  return result;
}

function git(args: string[]): string {
  return spawnSync('git', args, { cwd: repo, encoding: 'utf8' }).stdout;
}

describe('Planted-bug runner (spec US1 #7, FR-017, FR-019)', () => {
  it('us1_07_accepted_planted_bug_fails_gate_10', () => {
    const name = 'us1_07-probe-accepted.patch';
    const result = run(plantedDir(name, applying), 'true');
    expect(result.status).not.toBe(0);
    expect(result.stderr + result.stdout).toMatch(
      new RegExp(`planted ${name}: ACCEPTED.*PR-9.*Probe::rule`),
    );
  });

  it('us1_07_patch_that_does_not_apply_fails_gate_10', () => {
    const name = 'us1_07-probe-stale.patch';
    const result = run(plantedDir(name, stale), 'true');
    expect(result.status).not.toBe(0);
    expect(result.stderr + result.stdout).toMatch(new RegExp(`planted ${name}: does not apply`));
  });

  it('us1_07_rejected_planted_bug_passes_gate_10', () => {
    const name = 'us1_07-probe-rejected.patch';
    const result = run(plantedDir(name, applying), 'false');
    expect(result.status).toBe(0);
    expect(result.stdout).toMatch(new RegExp(`planted ${name}: rejected`));
  });
});
