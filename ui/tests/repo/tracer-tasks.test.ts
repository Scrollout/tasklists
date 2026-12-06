import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const checker = join(repo, 'presets/tracer-tasks/scripts/check-tracer-tasks.sh');
// generated-*.md: real /speckit-tasks dry runs (002: 51 tasks, first end to end at T015; sample:
// 33 tasks, T014). Later template wording fixes did not change the checked structure.
const fixtures = join(import.meta.dirname, 'fixtures/tracer-tasks');
const valid = readFileSync(join(fixtures, 'valid.md'), 'utf8');
// Tasks allowed before the first **End to end**: task in these tests.
const RUNWAY = '25';

function check(
  content: string,
  env: Record<string, string> = {},
): { status: number | null; output: string } {
  const dir = mkdtempSync(join(tmpdir(), 'tracer-tasks-'));
  const file = join(dir, 'tasks.md');
  writeFileSync(file, content);
  const run = spawnSync('bash', [checker, file], {
    encoding: 'utf8',
    env: { ...process.env, MAX_TASKS_BEFORE_END_TO_END: RUNWAY, ...env },
  });
  return { status: run.status, output: `${run.stdout}${run.stderr}` };
}

function replaceLine(content: string, start: string, next: string | null): string {
  const lines = content.split('\n');
  const index = lines.findIndex((l) => l.startsWith(start));
  expect(index, `fixture line ${start}`).toBeGreaterThan(-1);
  if (next === null) lines.splice(index, 1);
  else lines[index] = next;
  return lines.join('\n');
}

describe('tracer order in tasks.md (presets/tracer-tasks/scripts/check-tracer-tasks.sh)', () => {
  it('tracer_01_valid_tasks_file_passes', () => {
    const result = check(valid);
    expect(result.output).toBe('');
    expect(result.status).toBe(0);
  });

  it('tracer_02_first_story_without_a_slice_fails', () => {
    const result = check(
      replaceLine(valid, '### Slice: ', '### Increment: create a list and see it after reload'),
    );
    expect(result.status).toBe(1);
    expect(result.output).toContain('User Story 1: first group is not "### Slice:"');
  });

  it('tracer_03_stock_layer_subheadings_fail', () => {
    const layered = valid
      .replace('### Slice: create a list and see it after reload', '### Tests for User Story 1')
      .replace(
        '### Increment: reject a blank title; show a notice when storage is down',
        '### Implementation for User Story 1',
      );
    const result = check(layered);
    expect(result.status).toBe(1);
    expect(result.output).toContain(
      'User Story 1: subheading "### Tests for User Story 1" splits the story by task type or layer; use "### Slice:" or "### Increment:"',
    );
  });

  it('tracer_04_task_outside_a_group_fails', () => {
    const result = check(
      valid.replace(
        '### Slice: create a list and see it after reload',
        '- [ ] T099 [US1] Add every domain type in `src/domain/`\n\n### Slice: create a list and see it after reload',
      ),
    );
    expect(result.status).toBe(1);
    expect(result.output).toContain(
      'User Story 1: task T099 is outside a "### Slice:" or "### Increment:" group',
    );
  });

  it('tracer_05_group_without_end_to_end_task_fails', () => {
    const result = check(replaceLine(valid, '- [ ] T018 ', null));
    expect(result.status).toBe(1);
    expect(result.output).toContain(
      'User Story 2: group "### Increment: rename a list; reject a stale rename" has no **End to end**: task',
    );
  });

  it('tracer_06_work_after_the_end_to_end_task_fails', () => {
    const lines = valid.split('\n');
    const work = lines.findIndex((l) => l.startsWith('- [ ] T013 '));
    const [moved] = lines.splice(work, 1);
    const e2e = lines.findIndex((l) => l.startsWith('- [ ] T014 '));
    lines.splice(e2e + 1, 0, moved ?? '');
    const result = check(lines.join('\n'));
    expect(result.status).toBe(1);
    expect(result.output).toContain(
      "User Story 1: task T013 comes after its group's **End to end**: task",
    );
  });

  it('tracer_07_group_with_only_an_end_to_end_task_fails', () => {
    let only = valid;
    for (const id of ['T015', 'T016', 'T017']) only = replaceLine(only, `- [ ] ${id} `, null);
    const result = check(only);
    expect(result.status).toBe(1);
    expect(result.output).toContain(
      'User Story 2: group "### Increment: rename a list; reject a stale rename" has no work before its **End to end**: task',
    );
  });

  it('tracer_08_long_runway_before_the_first_end_to_end_run_fails', () => {
    const result = check(valid, { MAX_TASKS_BEFORE_END_TO_END: '5' });
    expect(result.status).toBe(1);
    expect(result.output).toContain(
      'first **End to end**: task is T010, task 10 in the file; the limit is 5 tasks before it',
    );
  });

  it('tracer_09_no_end_to_end_task_at_all_fails', () => {
    const result = check(valid.replaceAll('**End to end**:', 'Run:'));
    expect(result.status).toBe(1);
    expect(result.output).toContain('no **End to end**: task');
  });

  it('tracer_10_leftover_template_section_fails', () => {
    const result = check(`${valid}\n## Tracer Tasks\n`);
    expect(result.status).toBe(1);
    expect(result.output).toContain('"Tracer Tasks" section left in the output');
  });

  it('tracer_11_file_without_story_phases_fails', () => {
    const result = check('# Tasks\n\n## Phase 1: Setup\n\n- [ ] T001 **End to end**: run it\n');
    expect(result.status).toBe(1);
    expect(result.output).toContain('no user story phase');
  });

  it('tracer_12_convergence_phase_from_speckit_converge_passes', () => {
    const result = check(
      `${valid}\n## Phase 7: Convergence\n\n- [ ] T021 Add the 413 test per FR-009 (missing)\n`,
    );
    expect(result.output).toBe('');
    expect(result.status).toBe(0);
  });
});

describe('generated tasks.md files (real /speckit-tasks dry runs with the preset)', () => {
  for (const name of ['generated-002.md', 'generated-sample.md']) {
    it(`generated_${name}_passes`, () => {
      const file = join(fixtures, name);
      expect(existsSync(file), name).toBe(true);
      const result = check(readFileSync(file, 'utf8'));
      expect(result.output).toBe('');
      expect(result.status).toBe(0);
    });
  }
});

describe('feature tasks files (just tracer-tasks)', () => {
  it('features_01_the_recipe_skips_features_before_003', () => {
    const run = spawnSync('bash', [checker, '--features', join(repo, 'specs')], {
      encoding: 'utf8',
      env: { ...process.env, FIRST_CHECKED_FEATURE: '3' },
    });
    expect(run.status, `${run.stdout}${run.stderr}`).toBe(0);
    expect(run.stdout).not.toContain('001-tasklists-tracer');
  });

  it('features_02_feature_001_shows_the_drift_the_preset_prevents', () => {
    const env: NodeJS.ProcessEnv = { ...process.env, MAX_TASKS_BEFORE_END_TO_END: RUNWAY };
    delete env.FIRST_CHECKED_FEATURE;
    const run = spawnSync('bash', [checker, '--features', join(repo, 'specs')], {
      encoding: 'utf8',
      env,
    });
    expect(run.status).toBe(1);
    expect(run.stdout).toContain(
      '001-tasklists-tracer/tasks.md: User Story 1: subheading "### Tests for User Story 1',
    );
    expect(run.stdout).toContain('001-tasklists-tracer/tasks.md: no **End to end**: task');
  });

  it('features_03_the_justfile_sets_both_variables', () => {
    const justfile = readFileSync(join(repo, 'justfile'), 'utf8');
    expect(justfile).toContain('first_checked_feature := env("FIRST_CHECKED_FEATURE", "3")');
    expect(justfile).toContain(
      `max_tasks_before_end_to_end := env("MAX_TASKS_BEFORE_END_TO_END", "${RUNWAY}")`,
    );
  });
});

describe('resolved tasks template (preset appended to the stock template)', () => {
  it('template_01_stock_template_is_kept_and_the_tracer_section_is_appended', () => {
    const run = spawnSync(
      'bash',
      [join(repo, '.specify/scripts/bash/resolve-template.sh'), 'tasks-template', '--json'],
      { cwd: repo, encoding: 'utf8' },
    );
    expect(run.status, run.stderr).toBe(0);
    const resolved = (JSON.parse(run.stdout) as { TEMPLATE_CONTENT: string }).TEMPLATE_CONTENT;
    const stock = readFileSync(join(repo, '.specify/templates/tasks-template.md'), 'utf8');
    expect(resolved.startsWith(stock)).toBe(true);
    const appended = resolved.slice(stock.length);
    expect(appended).toContain('## Tracer Tasks');
    expect(appended).toContain('### Slice: ');
    expect(appended).toContain('### Increment: ');
    expect(appended).toContain('**End to end**:');
    expect(appended).toContain('"Within Each User Story"');
  });
});
