import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');

/** Node version of the Dockerfile's `NODE_IMAGE` (e.g. `node:24.22.1-alpine@sha256:...` → 24.22.1). */
function dockerNodeVersion(): string {
  const match = /^ARG NODE_IMAGE=node:(\d+\.\d+\.\d+)/m.exec(read('../../Dockerfile'));
  if (!match) throw new Error('NODE_IMAGE not found in the Dockerfile');
  return match[1];
}

describe('Node version (tooling parity)', () => {
  it('is one pinned version for CI (.nvmrc) and the Dockerfile', () => {
    expect(read('../.nvmrc').trim()).toBe(dockerNodeVersion());
  });

  it('is the version the CI setup-node step reads', () => {
    expect(read('../../.github/workflows/ci.yml')).toMatch(/node-version-file: ui\/\.nvmrc/);
  });

  it('limits engines.node to the same major line', () => {
    const { engines } = JSON.parse(read('../package.json')) as { engines: { node: string } };
    const [major] = dockerNodeVersion().split('.');
    expect(engines.node).toBe(`>=${dockerNodeVersion()} <${Number(major) + 1}`);
  });
});
