---

## Tracer Checkpoints

<!--
  ============================================================================
  Added by the traceable-delivery preset.

  The /speckit-tasks command MUST weave the tasks below into the phases above:
  real task IDs in execution order, story labels, and exact file paths.
  DO NOT keep this section as a separate phase in the generated tasks.md.

  Take command names, analyzers, review tools, and the security standard from
  the project's constitution and agent instructions (e.g. AGENTS.md, CLAUDE.md).
  If the project names none: write the task with the gap stated, e.g.
  "No security standard named in the constitution: decide one or record none".
  ============================================================================
-->

**Purpose**: Find gaps inside each story, not after the feature. A checkpoint task is done
when it has no open finding: fix each finding in that task, or add one task per finding right
after the checkpoint task that found it. Keep the four story checkpoint tasks last in the story
phase, in the order below, followed by the phase's **Checkpoint** line.

### In Phase 1 (Setup)

- [ ] TXXX Walking skeleton: send one request through every layer and back, with its end-to-end test, before any other story task (e.g. UI form → API → domain → storage → page after reload). If the feature only extends an existing path: name that path and its end-to-end test instead
- [ ] TXXX Tooling parity: every analyzer that CI or a quality server runs also runs in the local check command; add the missing ones before story work starts

### In Phase 2 (Foundational)

- [ ] TXXX Map the security standard named in the constitution (e.g. OWASP ASVS level 1) to this feature: list each applicable control with the task that covers it, or defer it with a reason and the phase that will cover it

### At the end of each user story phase, before its Checkpoint line

- [ ] TXXX [USn] Run the full local check command and fix every finding in this story's changes
- [ ] TXXX [USn] Review this story's changes with a scoped code review; add one task to this phase per accepted finding
- [ ] TXXX [USn] Reconcile the documents with the code: spec.md, data-model.md, contracts/ and plan.md describe what this story built; record each change in the task
- [ ] TXXX [USn] Confirm every fault requirement of this story (invalid input, failed read or write, conflicting request) has a test that fails without its handling

### In the final phase

- [ ] TXXX Count the late tasks: tasks added after the last story checkpoint (e.g. by convergence, review, or CI findings), grouped by cause (analyzer, review, security, document drift, fault decision, infrastructure); record the counts in this task
