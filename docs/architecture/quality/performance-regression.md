---
type: Quality Scenario
title: No performance regression
description: A regression of a metric that `just perf` measures, against the main baseline, fails CI even when the value stays within its budget.
tags: ["10", performance]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:33:08Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: justfile
    resource: ../../../justfile
    title: justfile, recipe perf-measure
  - id: budgets-js
    resource: ../../../tests/load/budgets.js
    title: tests/load/budgets.js
  - id: compare-budgets
    resource: ../../../scripts/compare-budgets.sh
    title: scripts/compare-budgets.sh
  - id: ci-doc
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T152)
---

# No performance regression

Stimulus: a pull request changes the image, the API, or the UI. Measure: each metric of the
`just perf` summary against the same metric of `main`; the rules for the allowed change and for
latency noise sit in [Principle VII](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is
part of the [quality requirements](../sections/10-quality-requirements.md).

# Compared metrics

The summary holds these metrics only:[^justfile]

- latency, idle memory, memory under load, and start to ready, from
  [`tests/load/budgets.js`](../../../tests/load/budgets.js)[^budgets-js]
- the story metrics of `tests/load/sc002.js` and `tests/load/sc003.js`[^justfile]
- the UI initial JavaScript size and the Lighthouse performance score[^justfile]

The image size and the PostgreSQL memory limit are not in the summary, so this check does not
compare them with `main` ([risk](../risks/image-size-not-compared.md)).[^justfile]

# Check

The `perf` gate measures `main` and the pull request on one runner.[^ci-doc]
[`scripts/compare-budgets.sh`](../../../scripts/compare-budgets.sh) compares the two summaries
and fails on a regression.[^compare-budgets] Open task T152 records that the comparison was
verified locally only ([risk](../risks/ci-baseline-unconfirmed.md)).[^tasks-001]

# Measured on

- Building blocks: [image](../building-blocks/image.md), [api](../building-blocks/api.md),
  [ui](../building-blocks/ui.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R14, testing map](../decisions/001-r14.md),
  [stack: load tests](../decisions/stack-load-tests.md).

[^constitution-vii]: Constitution, Principle VII

[^justfile]: justfile, recipe perf-measure

[^budgets-js]: tests/load/budgets.js

[^compare-budgets]: scripts/compare-budgets.sh

[^ci-doc]: AGENTS.md, CI

[^tasks-001]: Spec 001, tasks (open task T152)
