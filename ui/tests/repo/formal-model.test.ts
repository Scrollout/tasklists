import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const formal = join(repo, 'formal');

describe('Project-level TLA+ model (constitution Principle V)', () => {
  it('formal_01_model_lives_in_formal_at_the_repository_root', () => {
    expect(existsSync(formal)).toBe(true);
    const modules = readdirSync(formal).filter((f) => f.endsWith('.tla'));
    expect(modules.length).toBeGreaterThan(0);
  });

  it('formal_02_every_module_has_a_matching_cfg', () => {
    const files = existsSync(formal) ? readdirSync(formal) : [];
    for (const tla of files.filter((f) => f.endsWith('.tla'))) {
      expect(files, tla).toContain(tla.replace(/\.tla$/, '.cfg'));
    }
  });

  it('formal_03_tlc_recipe_checks_every_module_not_one_named_file', () => {
    const justfile = readFileSync(join(repo, 'justfile'), 'utf8');
    const start = justfile.indexOf('\ntlc:');
    expect(start).toBeGreaterThan(-1);
    const body = justfile.slice(start).split('\n\n')[0] ?? '';
    expect(body).toContain('formal/*.tla');
    expect(body).not.toMatch(/Tasklists\.tla/);
  });

  it('formal_04_no_current_path_names_a_feature_scoped_model', () => {
    const justfile = readFileSync(join(repo, 'justfile'), 'utf8');
    expect(justfile).not.toContain('specs/001-tasklists-tracer/formal');
  });
});
