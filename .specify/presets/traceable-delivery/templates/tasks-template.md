---

## Traceable Delivery Tasks

<!--
  ============================================================================
  Added by the traceable-delivery preset.

  The /speckit-tasks command MUST weave the tasks below into the phases above:
  real task IDs in execution order, story labels, and exact file paths.
  DO NOT keep this section as a separate phase in the generated tasks.md:
  copy only the tasks; the Purpose lines and the subheadings below say where
  each task goes and are not copied.

  Start each of these tasks with its bold lead-in exactly as written below
  (e.g. "**Local checks**:"), right after the task ID and labels. A checker
  (check-tasks-checkpoints.sh) finds the tasks by these lead-ins only.

  How these tasks fit the rest of this template and Spec Kit:
  - Tooling parity: merge it with the template's linting setup task if both apply
  - Security mapping: it replaces a generic "Security hardening" task in the
    final phase; put each deferred control in the phase the mapping names
  - Fault tests: this preset requests tests for fault requirements, so the
    "Tests are OPTIONAL" note above does not apply to them
  - The phase's **Checkpoint** line stays as the template shows it; the
    story-end tasks come before it
  - Late tasks are not a generated task: /speckit-converge appends its
    "Phase N: Convergence" sections after the final phase, and the checker
    counts late tasks from git history (check-tasks-checkpoints.sh --late)

  Take command names, analyzers, review tools, and the security standard from
  the project's constitution and agent instructions (e.g. AGENTS.md, CLAUDE.md).
  If the project names none: write the task with the gap stated, e.g.
  "No security standard named in the constitution: decide one or record none".
  ============================================================================
-->

**Purpose**: Find gaps inside each story, not after the feature.

- Story work comes before the first story-end task; the four story-end tasks follow, in the
  order below
- A story-end task is done when it has no open finding: fix the finding in that task, or add
  a `**Finding**:` task right after it, with the next free task ID (IDs stay unique; never
  renumber)

### In Phase 1 (Setup)

- [ ] TXXX **Tooling parity**: every analyzer that CI or a quality server runs also runs in the local check command; add the missing ones before story work starts

### In Phase 2 (Foundational)

- [ ] TXXX **Security mapping**: map the security standard named in the constitution (e.g. OWASP ASVS level 1) to this feature: list each applicable control with the task that covers it, or defer it with a reason and the phase that will cover it; record the mapping in plan.md

### First task of the P1 user story phase

- [ ] TXXX [US1] **Walking skeleton**: send one request through every layer and back, with its end-to-end test, before any other story task (e.g. UI form → API → domain → storage → page after reload). If the feature only extends an existing path: name that path and its end-to-end test instead

### Story-end tasks: last in each user story phase, before its Checkpoint line

- [ ] TXXX [USn] **Local checks**: run the full local check command and fix every finding in this story's changes
- [ ] TXXX [USn] **Scoped review**: review this story's changes with a scoped code review
- [ ] TXXX [USn] **Decisions recorded**: every behavior decision made while building this story (e.g. a new rejection rule, a limit, an error mapping) is a requirement in spec.md or a rule in data-model.md; leave the rest of document drift to a convergence pass (e.g. `/speckit-converge`) and automated copy checks
- [ ] TXXX [USn] **Fault tests**: confirm every fault requirement of this story (invalid input, failed read or write, conflicting request) has a test that fails without its handling; if the story has no fault requirement, say so in this task
