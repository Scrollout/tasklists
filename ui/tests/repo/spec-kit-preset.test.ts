import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const source = join(repo, 'presets', 'tracer-tasks');
const installed = join(repo, '.specify', 'presets', 'tracer-tasks');

function files(dir: string): string[] {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(dir, join(entry.parentPath, entry.name)))
    .sort();
}

describe('Spec Kit preset tracer-tasks (source in presets/, installed copy in .specify/)', () => {
  it('preset_01_installed_copy_has_the_same_files_as_the_source', () => {
    expect(existsSync(installed), 'run: specify preset add --dev presets/tracer-tasks').toBe(true);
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

  it('preset_03_no_project_override_hides_the_preset_tasks_template', () => {
    const overrides = join(repo, '.specify', 'templates', 'overrides');
    for (const name of ['tasks-template.md']) {
      expect(existsSync(join(overrides, name)), name).toBe(false);
    }
  });
});
