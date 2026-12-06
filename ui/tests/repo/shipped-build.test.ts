import { spawnSync } from 'node:child_process';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;

describe('Shipped build (spec US1 #9, FR-011)', () => {
  it('us1_09_shipped_build_has_no_proof_code', () => {
    const result = spawnSync('cargo', ['tree', '-e', 'normal', '-p', 'api', '--prefix', 'none'], {
      cwd: repo,
      encoding: 'utf8',
    });
    expect(result.status, result.stderr).toBe(0);
    const crates = result.stdout.split('\n').map((line) => line.split(' ')[0]);
    expect(crates).not.toContain('vstd');
    expect(crates).not.toContain('verus-trusted');
  });
});
