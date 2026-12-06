# Tracer Tasks preset

A [Spec Kit](https://github.com/github/spec-kit) preset that keeps `tasks.md` in tracer-bullet
order ("Tracer Bullets", *The Pragmatic Programmer*, Topic 12): a thin slice through every
layer first, then growth by scenario, never by layer.

## The drift it prevents

Feature 001 of this repository was meant as a tracer, but its `tasks.md` followed the stock
template's order:

| Drift | In 001's `tasks.md` | Cause in the stock template |
|-------|---------------------|-----------------------------|
| Long runway | 40 Setup and Foundational tasks before any story task | "Foundational ... BLOCKS all user stories" |
| Layer by layer | US1: tests for every layer (T041–T060), then domain → storage → use cases → API → UI (T061–T088) | "Within Each User Story": models before services before endpoints |
| Late end-to-end feedback | First end-to-end run at T089, task 89 | Both of the above |
| Full width at once | All 23 US1 scenarios built together | "Tests for" / "Implementation for" split per story |

## What it changes

One template, `tasks-template`, with strategy `append`: the stock template stays whole, and a
"Tracer Tasks" section tells `/speckit-tasks` to replace four stock rules:

| Stock rule | Preset rule |
|------------|-------------|
| Models → services → endpoints within a story | `### Slice:` and `### Increment:` groups, each one or a few scenarios through every layer |
| Foundational blocks all stories | Setup and Foundational hold only what the first slice needs |
| `### Tests for` / `### Implementation for` subheadings | Each group: failing tests first, then code in each layer, then an `**End to end**:` task |
| "Parallel Example": tests, then models | `[P]` tasks inside one slice or increment |

Everything else in the stock template stays: task format, IDs, story labels, `[P]`, phases,
`**Checkpoint**` lines, the final phase. `/speckit-converge` phases appended later are not
checked.

## Validate

```bash
.specify/presets/tracer-tasks/scripts/check-tracer-tasks.sh specs/003-name/tasks.md
.specify/presets/tracer-tasks/scripts/check-tracer-tasks.sh --features specs
```

The checker (Bash and awk) reads only the `### Slice:` / `### Increment:` subheadings and the
`**End to end**:` lead-in, never the wording. It prints one line per problem and exits 1:

- a story phase with other subheadings (e.g. `### Tests for User Story 1`)
- a first story phase that does not open with `### Slice:`
- a task outside a group, a group without work or without an `**End to end**:` task, or work
  after that task
- a first `**End to end**:` task later than `MAX_TASKS_BEFORE_END_TO_END` tasks (default 25)

Settings: `FIRST_CHECKED_FEATURE` (default 1) skips features that predate the preset;
`MAX_TASKS_BEFORE_END_TO_END` (default 25) sets the runway.

## Install

```bash
specify preset add --dev path/to/tracer-tasks
.specify/scripts/bash/resolve-template.sh tasks-template --json | jq -r .TEMPLATE_CONTENT | tail -60
```

A project override `.specify/templates/overrides/tasks-template.md` wins over this preset;
remove it to use the preset.

## Requirements

- Spec Kit 1.4.7 or later (verified with 1.4.7)
