# Traceable Delivery preset

A [Spec Kit](https://github.com/github/spec-kit) preset for tracer-first delivery
("Tracer Bullets", *The Pragmatic Programmer*, Topic 12) with fewer gaps found late.

## What it changes

| Template | Strategy | Change |
|----------|----------|--------|
| `spec-template` | `replace` | Functional requirements in EARS form, with fault coverage (invalid input, failed reads and writes, conflicts) |
| `tasks-template` | `append` | A "Traceable Delivery Tasks" section that `/speckit-tasks` weaves into the phases |

The tasks template keeps the stock Spec Kit template and appends to it, so Spec Kit upgrades
to the stock template still apply.

Tasks the preset adds to each generated `tasks.md`:

- **Setup**: tooling parity (every CI and quality-server analyzer also runs locally)
- **Foundational**: the security standard named in the constitution, mapped to tasks or
  deferred with a reason
- **First task of the P1 story**: a walking skeleton (one request through every layer, with its
  end-to-end test), or the existing path the feature extends
- **End of each story**: full local checks; a scoped code review; behavior decisions recorded in
  the spec; a failing-first test for each fault requirement

Project details stay out of the template: commands, analyzers and the security standard come
from the project's constitution and agent instructions (e.g. `AGENTS.md`).

## How it fits Spec Kit

| Spec Kit part | Relation |
|---------------|----------|
| Stock tasks template | Kept whole; the preset adds a section and says where its tasks go |
| "Tests are OPTIONAL" note | Does not apply to fault requirements: the preset requests those tests |
| Setup linting task | **Tooling parity** merges with it |
| "Security hardening" in the final phase | Replaced by **Security mapping**, which names the phase for each deferred control |
| `**Checkpoint**` lines | Kept; the story-end tasks come before them |
| `/speckit-implement` | Runs the preset's tasks like any other; a `**Finding**:` task takes the next free ID |
| `/speckit-converge` | Appends `## Phase N: Convergence` after the final phase; the checker does not check those phases |
| Late tasks | Counted from git history (`--late`), not by a generated task |

## Why

Feature 001 of this repository needed 54 of its 175 tasks after `tasks.md` was first committed
(`--late`). By cause, for the 51 in phases after the stories:

| Cause | Tasks | Task that moves it into the story |
|-------|-------|-----------------------------------|
| Analyzer and review findings | 21 | Local checks, scoped review, tooling parity |
| Security standard (ASVS) | 11 | Security mapping |
| Fault and edge-case decisions | 8 | Fault tests, scoped review |
| Documents out of sync with code | 6 | Decisions recorded (behavior decisions only; the rest: a convergence pass, copy checks) |
| Infrastructure, CI, performance | 5 | Walking skeleton |

Feature 002 needed 13 of 48. Measure the preset with `--late` on each feature against these
baselines.

## Validate

Generated tasks are checked by lead-in, not by wording: the template asks for a fixed bold
opening on each task (`**Tooling parity**:`, `**Security mapping**:`, `**Walking skeleton**:`,
`**Local checks**:`, `**Scoped review**:`, `**Decisions recorded**:`, `**Fault tests**:`;
`**Finding**:` for tasks a story-end task adds).

```bash
.specify/presets/traceable-delivery/scripts/check-tasks-checkpoints.sh specs/003-name/tasks.md
.specify/presets/traceable-delivery/scripts/check-tasks-checkpoints.sh --features specs
.specify/presets/traceable-delivery/scripts/check-tasks-checkpoints.sh --late specs/003-name/tasks.md
```

The script ships in this preset (`scripts/`) and needs only Bash, awk and git. It prints one
line per problem (e.g. `User Story 2: no **Scoped review**: task`) and exits 1. If older
features predate the preset: set `FIRST_CHECKED_FEATURE` (default 1) to the first feature built
with it.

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
