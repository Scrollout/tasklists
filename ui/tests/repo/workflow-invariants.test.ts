// Project rules on `.github/workflows/*.yml` that actionlint and zizmor do not check. Each rule
// names the incident that added it; add a rule when a review finds a new kind of workflow bug.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const repo = new URL('../../../', import.meta.url).pathname;
const workflowsDir = '.github/workflows';

interface Step {
  name?: string;
  run?: string;
}
interface Workflow {
  jobs?: Record<string, { steps?: Step[] }>;
}

/** Every `run:` block of every workflow, labeled `<file> › <job> › <step>`. */
function runBlocks(): { label: string; run: string }[] {
  const blocks: { label: string; run: string }[] = [];
  for (const file of readdirSync(join(repo, workflowsDir))) {
    if (!/\.ya?ml$/.test(file)) continue;
    const workflow = parse(readFileSync(join(repo, workflowsDir, file), 'utf8')) as Workflow;
    for (const [job, { steps = [] }] of Object.entries(workflow.jobs ?? {})) {
      for (const [index, step] of steps.entries()) {
        if (typeof step.run !== 'string') continue;
        blocks.push({ label: `${file} › ${job} › ${step.name ?? `step ${index}`}`, run: step.run });
      }
    }
  }
  return blocks;
}

// A repo script path: `scripts/<name>.sh`, optionally after `./`.
const scriptPath = /(\.\/)?scripts\/[\w.-]+\.sh/g;
// What may stand right before a command word in a shell line.
const commandStart = /(^|[\s;&|(`])$/;

describe('Workflow invariants', () => {
  // Incident: run 47590099246 on pull request #2. The `Decide` step ended
  // `} >> "$GITHUB_OUTPUT"scripts/ci-decide.sh`, so the script never ran and every gate skipped.
  it('every_script_a_workflow_runs_is_its_own_word_and_exists', () => {
    const problems: string[] = [];
    for (const { label, run } of runBlocks()) {
      for (const line of run.split('\n')) {
        if (line.trimStart().startsWith('#')) continue;
        for (const match of line.matchAll(scriptPath)) {
          const before = line.slice(0, match.index);
          if (!commandStart.test(before)) {
            problems.push(
              `${label}: \`${match[0]}\` is glued to the text before it: ${line.trim()}`,
            );
          }
          const path = match[0].replace(/^\.\//, '');
          if (!existsSync(join(repo, path))) problems.push(`${label}: ${path} does not exist`);
        }
      }
    }
    expect(problems).toEqual([]);
  });

  it('the_decide_step_runs_ci_decide', () => {
    const decide = runBlocks().find(({ label }) => label === 'ci.yml › changes › Decide');
    expect(decide?.run.trim()).toBe('scripts/ci-decide.sh');
  });
});
