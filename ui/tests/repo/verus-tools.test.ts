import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const script = join(repo, 'scripts/verus-tools.sh');
const pinnedVersion = '0.0.0-test';
const unreachableUrl = 'http://127.0.0.1:9/verus.zip';
const someHash = 'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90';

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function run(env: Record<string, string>) {
  return spawnSync('bash', [script, pinnedVersion, someHash, '1.100.0'], {
    env: { ...process.env, ...env },
    encoding: 'utf8',
  });
}

describe('Verus tools install (spec US1 #10, FR-014)', () => {
  it('us1_10_download_failure_fails_the_proof_tool_install', () => {
    const cache = mkdtempSync(join(tmpdir(), 'verus-cache-'));
    dirs.push(cache);
    const result = run({ VERUS_URL: unreachableUrl, VERUS_CACHE_DIR: cache });
    expect(result.status).not.toBe(0);
    expect(result.stderr).toMatch(/download failed/i);
  });

  it('us1_10_checksum_mismatch_fails_the_proof_tool_install', () => {
    const cache = mkdtempSync(join(tmpdir(), 'verus-cache-'));
    dirs.push(cache);
    mkdirSync(cache, { recursive: true });
    writeFileSync(join(cache, 'verus.zip'), 'not the release');
    const result = run({ VERUS_URL: unreachableUrl, VERUS_CACHE_DIR: cache });
    expect(result.status).not.toBe(0);
    expect(result.stderr).toMatch(/checksum mismatch/i);
  });
});
