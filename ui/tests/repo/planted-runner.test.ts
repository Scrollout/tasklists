import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/check-planted-bugs.sh');
const header = '# PR-9 · Probe::rule · 001 FR-000: probe bug';
const restorePatch = 'us2_05-restore-accepts-101.patch';
const gapPatch = 'us2_05-restore-accepts-gap.patch';
/** File mode of an executable script: owner read, write, run; others read, run. */
const EXECUTABLE = 0o755;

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

/** Worktrees under `target/planted/`, the runner's own; other test files make worktrees elsewhere. */
const runnerWorktrees = () =>
  git(['worktree', 'list'])
    .split('\n')
    .filter((line) => line.includes('/target/planted/'));

function run(dir: string, proofCmd: string) {
  const worktreesBefore = runnerWorktrees();
  const result = spawnSync('bash', [script], {
    cwd: repo,
    env: { ...process.env, PLANTED_DIR: dir, PROOF_CMD: proofCmd },
    encoding: 'utf8',
  });
  // The temporary worktree is gone, whatever the outcome.
  expect(runnerWorktrees()).toEqual(worktreesBefore);
  const leftovers = existsSync(join(repo, 'target/planted'))
    ? readdirSync(join(repo, 'target/planted'))
    : [];
  expect(leftovers).toEqual([]);
  return result;
}

// The grouped path (no PROOF_CMD): VERUS_CMD replaces `cargo verus` and prints Verus-style output.
function runGrouped(dir: string, verusCmd: string) {
  const worktreesBefore = runnerWorktrees();
  const result = spawnSync('bash', [script], {
    cwd: repo,
    env: { ...process.env, PLANTED_DIR: dir, VERUS_CMD: verusCmd },
    encoding: 'utf8',
  });
  expect(runnerWorktrees()).toEqual(worktreesBefore);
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
    // Neutral wording: the runner also re-checks planted UI bugs (spec 003 FR-014).
    expect(result.stderr + result.stdout).toMatch(/ACCEPTED — the check of PR-9 \(Probe::rule\)/);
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

  it('us1_07_error_in_one_function_does_not_reject_a_patch_of_the_next_function', () => {
    // Both us2_05 patches target adjacent functions (`restore`, then `first_stored_fault`), so
    // they share one Verus run. The stub proof reports one error, inside `restore` only: the
    // `restore` patch is rejected, and the `first_stored_fault` patch MUST be reported ACCEPTED.
    const dir = mkdtempSync(join(tmpdir(), 'planted-'));
    dirs.push(dir);
    for (const name of [restorePatch, gapPatch]) {
      copyFileSync(join(repo, 'proofs/planted', name), join(dir, name));
    }
    const stub = join(dir, 'verus-stub.sh');
    writeFileSync(
      stub,
      [
        '#!/usr/bin/env bash',
        "line=$(grep -n '^    pub fn restore(' crates/domain/src/task_list.rs | cut -d: -f1)",
        "echo 'error: postcondition not satisfied'",
        'echo "   --> crates/domain/src/task_list.rs:$((line + 1)):9"',
        "echo 'verification results:: 1 verified, 1 errors'",
        '',
      ].join('\n'),
    );
    chmodSync(stub, EXECUTABLE);
    const result = runGrouped(dir, stub);
    expect(result.status).not.toBe(0);
    expect(result.stdout).toMatch(new RegExp(`planted ${restorePatch}: rejected`));
    expect(result.stdout).toMatch(
      new RegExp(`planted ${gapPatch}: ACCEPTED.*TaskList::first_stored_fault`),
    );
  });

  it('us1_07_colored_verus_errors_still_reject_the_planted_bug', () => {
    // CI sets CARGO_TERM_COLOR=always, so Verus wraps `error` and `-->` in color codes (run
    // 47591153935: all 12 planted bugs read as ACCEPTED). The stub prints colored output.
    const dir = mkdtempSync(join(tmpdir(), 'planted-'));
    dirs.push(dir);
    copyFileSync(join(repo, 'proofs/planted', restorePatch), join(dir, restorePatch));
    const stub = join(dir, 'verus-stub.sh');
    writeFileSync(
      stub,
      [
        '#!/usr/bin/env bash',
        "line=$(grep -n '^    pub fn restore(' crates/domain/src/task_list.rs | cut -d: -f1)",
        String.raw`printf '\033[1m\033[91merror\033[0m\033[1m: postcondition not satisfied\033[0m\n'`,
        String.raw`printf '   \033[1m\033[94m--> \033[0mcrates/domain/src/task_list.rs:%s:9\n' "$((line + 1))"`,
        "echo 'verification results:: 1 verified, 1 errors'",
        '',
      ].join('\n'),
    );
    chmodSync(stub, EXECUTABLE);
    const result = runGrouped(dir, stub);
    expect(result.stdout).toMatch(
      new RegExp(`planted ${restorePatch}: rejected \\(postcondition not satisfied\\)`),
    );
    expect(result.status).toBe(0);
  });
});
