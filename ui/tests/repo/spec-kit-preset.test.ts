import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const source = join(repo, 'presets', 'traceable-delivery');
const installed = join(repo, '.specify', 'presets', 'traceable-delivery');

function files(dir: string): string[] {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(dir, join(entry.parentPath, entry.name)))
    .sort();
}

describe('Spec Kit preset traceable-delivery (source in presets/, installed copy in .specify/)', () => {
  it('preset_01_installed_copy_has_the_same_files_as_the_source', () => {
    expect(existsSync(installed), 'run: specify preset add --dev presets/traceable-delivery').toBe(
      true,
    );
    expect(files(installed)).toEqual(files(source));
  });

  it('preset_02_installed_copy_matches_the_source_byte_for_byte', () => {
    for (const file of files(source)) {
      const copy = join(installed, file);
      expect(existsSync(copy), file).toBe(true);
      expect(readFileSync(copy, 'utf8'), `${file}: reinstall the preset`).toBe(
        readFileSync(join(source, file), 'utf8'),
      );
    }
  });

  it('preset_03_no_project_override_hides_the_preset_templates', () => {
    const overrides = join(repo, '.specify', 'templates', 'overrides');
    for (const name of ['spec-template.md', 'tasks-template.md']) {
      expect(existsSync(join(overrides, name)), name).toBe(false);
    }
  });
});
