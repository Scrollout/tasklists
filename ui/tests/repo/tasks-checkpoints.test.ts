import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const checker = join(repo, 'presets/traceable-delivery/scripts/check-tasks-checkpoints.sh');
const valid = readFileSync(
  join(import.meta.dirname, 'fixtures/tasks-checkpoints/valid.md'),
  'utf8',
);
const LEAD_INS = [
  'Walking skeleton',
  'Tooling parity',
  'Security mapping',
  'Local checks',
  'Scoped review',
  'Document sync',
  'Fault tests',
  'Late-task count',
];

function check(content: string): { status: number | null; output: string } {
  const dir = mkdtempSync(join(tmpdir(), 'tasks-checkpoints-'));
  const file = join(dir, 'tasks.md');
  writeFileSync(file, content);
  const run = spawnSync('bash', [checker, file], { encoding: 'utf8' });
  return { status: run.status, output: `${run.stdout}${run.stderr}` };
}

function without(content: string, line: string): string {
  const lines = content.split('\n');
  const index = lines.findIndex((l) => l.startsWith(line));
  expect(index, `fixture line ${line}`).toBeGreaterThan(-1);
  lines.splice(index, 1);
  return lines.join('\n');
}

describe('tasks.md checker for the traceable-delivery preset (scripts/check-tasks-checkpoints.sh)', () => {
  it('checkpoints_01_valid_tasks_file_passes', () => {
    const result = check(valid);
    expect(result.output).toBe('');
    expect(result.status).toBe(0);
  });

  it('checkpoints_01b_tasks_generated_by_speckit_tasks_with_the_preset_pass', () => {
    // Real /speckit-tasks output for 002's spec and plan with preset v0.2.0 (dry run, 54 tasks).
    const generated = readFileSync(
      join(import.meta.dirname, 'fixtures/tasks-checkpoints/generated-002.md'),
      'utf8',
    );
    const result = check(generated);
    expect(result.output).toBe('');
    expect(result.status).toBe(0);
  });

  it('checkpoints_02_missing_walking_skeleton_fails', () => {
    const result = check(without(valid, '- [ ] T001 '));
    expect(result.status).toBe(1);
    expect(result.output).toContain('Setup: no **Walking skeleton**: task');
  });

  it('checkpoints_03_missing_tooling_parity_fails', () => {
    const result = check(without(valid, '- [ ] T002 '));
    expect(result.status).toBe(1);
    expect(result.output).toContain('Setup: no **Tooling parity**: task');
  });

  it('checkpoints_04_missing_security_mapping_fails', () => {
    const result = check(without(valid, '- [ ] T004 '));
    expect(result.status).toBe(1);
    expect(result.output).toContain('Foundational: no **Security mapping**: task');
  });

  it('checkpoints_05_missing_review_in_one_story_fails_and_names_the_story', () => {
    const result = check(without(valid, '- [ ] T015 '));
    expect(result.status).toBe(1);
    expect(result.output).toContain('User Story 2: no **Scoped review**: task');
    expect(result.output).not.toContain('User Story 1:');
  });

  it('checkpoints_06_checkpoint_tasks_before_story_work_fail', () => {
    const lines = valid.split('\n');
    const work = lines.findIndex((l) => l.startsWith('- [ ] T013 '));
    const [moved] = lines.splice(work, 1);
    const fault = lines.findIndex((l) => l.startsWith('- [ ] T017 '));
    lines.splice(fault + 1, 0, moved ?? '');
    const result = check(lines.join('\n'));
    expect(result.status).toBe(1);
    expect(result.output).toContain('User Story 2: task T013 comes after the checkpoint tasks');
  });

  it('checkpoints_07_checkpoint_tasks_out_of_order_fail', () => {
    const swapped = valid
      .replace('T016 [US2] **Document sync**', 'T016 [US2] **SWAP**')
      .replace('T017 [US2] **Fault tests**', 'T017 [US2] **Document sync**')
      .replace('T016 [US2] **SWAP**', 'T016 [US2] **Fault tests**');
    const result = check(swapped);
    expect(result.status).toBe(1);
    expect(result.output).toContain('User Story 2: checkpoint tasks out of order');
  });

  it('checkpoints_08_task_after_the_story_checkpoint_line_fails', () => {
    const result = check(
      valid.replace(
        '**Checkpoint**: User Stories 1 and 2 work on their own',
        '**Checkpoint**: User Stories 1 and 2 work on their own\n\n- [ ] T099 [US2] Late story work',
      ),
    );
    expect(result.status).toBe(1);
    expect(result.output).toContain('User Story 2: task T099 comes after the **Checkpoint** line');
  });

  it('checkpoints_09_missing_late_task_count_fails', () => {
    const result = check(without(valid, '- [ ] T019 '));
    expect(result.status).toBe(1);
    expect(result.output).toContain('no **Late-task count**: task after the last story');
  });

  it('checkpoints_10_leftover_template_section_fails', () => {
    const result = check(`${valid}\n## Tracer Checkpoints\n`);
    expect(result.status).toBe(1);
    expect(result.output).toContain('"Tracer Checkpoints" section left in the output');
  });

  it('checkpoints_11_file_without_story_phases_fails', () => {
    const result = check('# Tasks\n\n## Phase 1: Setup\n');
    expect(result.status).toBe(1);
    expect(result.output).toContain('no user story phase');
  });

  it('checkpoints_12_every_lead_in_the_checker_reads_is_in_the_preset_template', () => {
    const template = readFileSync(
      join(repo, 'presets/traceable-delivery/templates/tasks-template.md'),
      'utf8',
    );
    const script = readFileSync(checker, 'utf8');
    for (const lead of LEAD_INS) {
      expect(template, lead).toContain(`**${lead}**:`);
      expect(script, lead).toContain(lead);
    }
  });
});

describe('Resolved tasks template (preset appended to the stock template)', () => {
  it('template_01_stock_template_is_kept_and_the_section_is_appended', () => {
    const run = spawnSync(
      'bash',
      [join(repo, '.specify/scripts/bash/resolve-template.sh'), 'tasks-template', '--json'],
      {
        cwd: repo,
        encoding: 'utf8',
      },
    );
    expect(run.status, run.stderr).toBe(0);
    const resolved = (JSON.parse(run.stdout) as { TEMPLATE_CONTENT: string }).TEMPLATE_CONTENT;
    const stock = readFileSync(join(repo, '.specify/templates/tasks-template.md'), 'utf8');
    expect(resolved.startsWith(stock)).toBe(true);
    const appended = resolved.slice(stock.length);
    expect(appended).toContain('## Tracer Checkpoints');
    for (const lead of LEAD_INS) {
      expect(appended, lead).toContain(`**${lead}**:`);
    }
  });
});

describe('Feature tasks files from 003 on (just tasks-checkpoints)', () => {
  it('features_01_the_recipe_checks_specs_from_003_and_skips_001_and_002', () => {
    const run = spawnSync('bash', [checker, '--features', join(repo, 'specs')], {
      encoding: 'utf8',
      env: { ...process.env, FIRST_CHECKED_FEATURE: '3' },
    });
    expect(run.status, `${run.stdout}${run.stderr}`).toBe(0);
    expect(run.stdout).not.toContain('001-tasklists-tracer');
    expect(run.stdout).not.toContain('002-proved-domain');
  });

  it('features_02_without_the_skip_the_pre_preset_features_fail', () => {
    const env = { ...process.env };
    delete env.FIRST_CHECKED_FEATURE;
    const run = spawnSync('bash', [checker, '--features', join(repo, 'specs')], {
      encoding: 'utf8',
      env,
    });
    expect(run.status).toBe(1);
    expect(run.stdout).toContain(
      '001-tasklists-tracer/tasks.md: Setup: no **Walking skeleton**: task',
    );
  });

  it('features_03_the_justfile_starts_at_feature_003', () => {
    const justfile = readFileSync(join(repo, 'justfile'), 'utf8');
    expect(justfile).toContain('first_checked_feature := env("FIRST_CHECKED_FEATURE", "3")');
    expect(justfile).toMatch(
      /FIRST_CHECKED_FEATURE=\{\{first_checked_feature\}\} presets\/traceable-delivery\/scripts\/check-tasks-checkpoints\.sh --features specs/,
    );
  });
});
