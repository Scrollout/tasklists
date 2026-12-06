import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

// Generated-input test tooling (spec 003 US1 #12–13, FR-013, FR-014, SC-005;
// contracts/ui-planted-bugs.md).
const ui = new URL('../../', import.meta.url).pathname;
const plantedDir = join(ui, 'tests/planted');
const SOURCE_FILE = /\.(ts|js|svelte)$/;
const IMPORTS_FAST_CHECK = /(from\s+|import\s*\(\s*|require\s*\(\s*)['"]fast-check['"]/;
/** `# <property id> · <test file> · 003 <requirement>: <what the bug does>` */
const PATCH_HEADER = /^# UP-\d+ · (\S+\.test\.ts) · 003 FR-\d{3}: \S.*$/;

function filesUnder(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? filesUnder(join(dir, entry.name)) : [join(dir, entry.name)],
  );
}

function plantedPatches(): string[] {
  return existsSync(plantedDir)
    ? readdirSync(plantedDir).filter((name) => name.endsWith('.patch'))
    : [];
}

describe('Generated-input test tooling (spec 003 US1 #12–13)', () => {
  it('us1_12_fast_check_is_a_dev_dependency_only', () => {
    const manifest = JSON.parse(readFileSync(join(ui, 'package.json'), 'utf8')) as {
      dependencies?: Record<string, string>;
      devDependencies?: Record<string, string>;
    };
    expect(manifest.devDependencies).toHaveProperty('fast-check');
    expect(manifest.dependencies ?? {}).not.toHaveProperty('fast-check');
  });

  it('us1_12_ui_src_never_imports_fast_check', () => {
    const importing = filesUnder(join(ui, 'src'))
      .filter((file) => SOURCE_FILE.test(file))
      .filter((file) => IMPORTS_FAST_CHECK.test(readFileSync(file, 'utf8')))
      .map((file) => relative(ui, file));
    expect(importing).toEqual([]);
  });

  it('us1_13_every_planted_patch_has_a_header_naming_a_test_file', () => {
    for (const name of plantedPatches()) {
      const lines = readFileSync(join(plantedDir, name), 'utf8').split('\n');
      const header = PATCH_HEADER.exec(lines[0] ?? '');
      expect(header, `${name}: first line must match ${PATCH_HEADER}`).not.toBeNull();
      expect(existsSync(join(ui, 'tests', header?.[1] ?? '')), `${name}: names a test file`).toBe(
        true,
      );
      const changed = lines.filter((line) => line.startsWith('+++ b/'));
      expect(changed, `${name}: changes exactly one file under ui/src/`).toHaveLength(1);
      expect(changed[0]).toMatch(/^\+\+\+ b\/ui\/src\//);
    }
  });
});
