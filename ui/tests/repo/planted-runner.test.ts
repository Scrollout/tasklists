import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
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

// A patch that adds a file with two top-level functions; the header names the first one.
const topLevelHeader = '# PR-9 · escape_value · 005 FR-001: probe bug';
const topLevel = `${topLevelHeader}
diff --git a/planted-probe.rs b/planted-probe.rs
new file mode 100644
--- /dev/null
+++ b/planted-probe.rs
@@ -0,0 +1,11 @@
+/// The probe function.
+#[cfg_attr(verus_only, verus_verify)]
+fn escape_value(first: u8) -> u8 {
+    first
+}
+
+/// The next function.
+#[cfg_attr(verus_only, verus_verify)]
+fn hex_digit(byte: u8) -> u8 {
+    byte
+}
`;
/** Line of `first` in the body of `escape_value` in `planted-probe.rs`. */
const INSIDE_ESCAPE_VALUE = 4;
/** Line of `byte` in the body of `hex_digit`, the next function. */
const INSIDE_HEX_DIGIT = 10;

/** A Verus stand-in that reports one error at `planted-probe.rs:<line>`. */
function verusStub(dir: string, line: number): string {
  const stub = join(dir, 'verus-stub.sh');
  writeFileSync(
    stub,
    [
      '#!/usr/bin/env bash',
      "echo 'error: postcondition not satisfied'",
      `echo '   --> planted-probe.rs:${String(line)}:5'`,
      "echo 'verification results:: 1 verified, 1 errors'",
      '',
    ].join('\n'),
  );
  chmodSync(stub, EXECUTABLE);
  return stub;
}

describe('Planted-bug runner, top-level functions and packages (005 US3 #5)', () => {
  const name = 'us1_03-probe-top-level.patch';

  it('us3_05_error_in_a_top_level_function_rejects_its_planted_bug', () => {
    const dir = plantedDir(name, topLevel);
    const result = runGrouped(dir, verusStub(dir, INSIDE_ESCAPE_VALUE));
    expect(result.stdout).toMatch(
      new RegExp(`planted ${name}: rejected \\(postcondition not satisfied\\)`),
    );
    expect(result.status).toBe(0);
  });

  it('us3_05_error_outside_a_top_level_function_does_not_reject_it', () => {
    const dir = plantedDir(name, topLevel);
    const result = runGrouped(dir, verusStub(dir, INSIDE_HEX_DIGIT));
    expect(result.stdout).toMatch(
      new RegExp(`planted ${name}: ACCEPTED — the check of PR-9 \\(escape_value\\)`),
    );
    expect(result.status).not.toBe(0);
  });

  it('us3_05_missing_verus_packages_fails_with_its_name', () => {
    const dir = plantedDir(name, topLevel);
    const env: NodeJS.ProcessEnv = {
      ...process.env,
      PLANTED_DIR: dir,
      VERUS_TARGET_DIR: 'target/verus',
      VERUS_BIN_DIR: dir,
      VERUS_RUST_TOOLCHAIN: 'none',
    };
    delete env.VERUS_PACKAGES;
    delete env.VERUS_CMD;
    delete env.PROOF_CMD;
    const worktreesBefore = runnerWorktrees();
    const result = spawnSync('bash', [script], { cwd: repo, env, encoding: 'utf8' });
    expect(runnerWorktrees()).toEqual(worktreesBefore);
    expect(result.status).not.toBe(0);
    expect(result.stderr + result.stdout).toContain(
      'VERUS_PACKAGES is not set (the justfile passes verus_packages)',
    );
  });
});

/** A patch that adds `crates/<crate>/src/probe.rs` with one function `<crate>` (dashes as `_`). */
const cratePatch = (
  crate: string,
) => `# PR-9 · ${crate.replaceAll('-', '_')} · 005 FR-001: probe bug in ${crate}
diff --git a/crates/${crate}/src/probe.rs b/crates/${crate}/src/probe.rs
new file mode 100644
--- /dev/null
+++ b/crates/${crate}/src/probe.rs
@@ -0,0 +1,3 @@
+fn ${crate.replaceAll('-', '_')}() -> u8 {
+    0
+}
`;

describe('Planted-bug runner, one crate per Verus call (005 US3 #5)', () => {
  it('us3_05_patches_of_two_crates_never_share_a_verus_call', () => {
    // A Verus error in `domain` stops Cargo before it checks `api`, which depends on it: an `api`
    // patch grouped with a `domain` patch reads as ACCEPTED (005 T022). Groups keep one crate.
    const dir = mkdtempSync(join(tmpdir(), 'planted-'));
    dirs.push(dir);
    const crates = ['planted-probe-a', 'planted-probe-b'];
    for (const crate of crates) {
      writeFileSync(join(dir, `us1_00-${crate}.patch`), cratePatch(crate));
    }
    const calls = join(dir, 'calls.log');
    const stub = join(dir, 'verus-stub.sh');
    writeFileSync(
      stub,
      [
        '#!/usr/bin/env bash',
        `echo call >> '${calls}'`,
        'for file in crates/*/src/probe.rs; do',
        "  echo 'error: postcondition not satisfied'",
        '  echo "   --> $file:2:5"',
        'done',
        "echo 'verification results:: 0 verified, 1 errors'",
        '',
      ].join('\n'),
    );
    chmodSync(stub, EXECUTABLE);
    const result = runGrouped(dir, stub);
    expect(result.stdout).toMatch(/planted us1_00-planted-probe-a\.patch: rejected/);
    expect(result.stdout).toMatch(/planted us1_00-planted-probe-b\.patch: rejected/);
    expect(result.status).toBe(0);
    expect(readFileSync(calls, 'utf8').trim().split('\n')).toHaveLength(crates.length);
  });
});
