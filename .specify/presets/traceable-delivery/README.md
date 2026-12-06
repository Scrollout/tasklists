# Traceable Delivery preset

A [Spec Kit](https://github.com/github/spec-kit) preset for tracer-first delivery
("Tracer Bullets", *The Pragmatic Programmer*, Topic 12) with fewer gaps found late.

## What it changes

| Template | Strategy | Change |
|----------|----------|--------|
| `spec-template` | `replace` | Functional requirements in EARS form, with fault coverage (invalid input, failed reads and writes, conflicts) |
| `tasks-template` | `append` | A "Tracer Checkpoints" section that `/speckit-tasks` weaves into the phases |

The tasks template keeps the stock Spec Kit template and appends to it, so Spec Kit upgrades
to the stock template still apply.

Tasks the preset adds to each generated `tasks.md`:

- **Setup**: a walking skeleton (one request through every layer, with its end-to-end test);
  tooling parity (every CI and quality-server analyzer also runs locally)
- **Foundational**: the security standard named in the constitution, mapped to tasks or
  deferred with a reason
- **End of each story**: full local checks; a scoped code review; documents reconciled with
  the code; a failing-first test for each fault requirement
- **Final phase**: a count of late tasks by cause

Project details stay out of the template: commands, analyzers and the security standard come
from the project's constitution and agent instructions (e.g. `AGENTS.md`).

## Why

Feature 001 of this repository (175 tasks) needed 51 tasks after its last story:

| Cause | Tasks | Checkpoint that moves it into the story |
|-------|-------|-----------------------------------------|
| Analyzer and review findings | 21 | Local checks, scoped review, tooling parity |
| Security standard (ASVS) | 11 | Security mapping in Foundational |
| Fault and edge-case decisions | 8 | Fault-test confirmation, review |
| Documents out of sync with code | 6 | Document reconciliation |
| Infrastructure, CI, performance | 5 | Walking skeleton |

Measure the preset by the late-task count of each feature against that baseline (51 of 175).

## Validate

Generated tasks are checked by lead-in, not by wording: the template asks for a fixed bold
opening on each checkpoint task (`**Walking skeleton**:`, `**Tooling parity**:`,
`**Security mapping**:`, `**Local checks**:`, `**Scoped review**:`, `**Document sync**:`,
`**Fault tests**:`, `**Late-task count**:`; `**Finding**:` for tasks a checkpoint adds).

```bash
.specify/presets/traceable-delivery/scripts/check-tasks-checkpoints.sh specs/003-name/tasks.md
.specify/presets/traceable-delivery/scripts/check-tasks-checkpoints.sh --features specs
```

The script ships in this preset (`scripts/`) and needs only Bash and awk. It prints one line
per problem (e.g. `User Story 2: no **Scoped review**: task`) and exits 1. If older features
predate the preset: set `FIRST_CHECKED_FEATURE` (default 1) to the first feature built with it.

## Install

From a local directory (development):

```bash
specify preset add --dev path/to/traceable-delivery
```

Check what resolves:

```bash
.specify/scripts/bash/resolve-template.sh tasks-template --json | jq -r .TEMPLATE_CONTENT | tail -40
```

A project override in `.specify/templates/overrides/` wins over this preset; remove an
override of `spec-template` or `tasks-template` to use the preset's version.

## Requirements

- Spec Kit 1.4.7 or later (verified with 1.4.7)
