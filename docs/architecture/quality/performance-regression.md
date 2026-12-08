---
type: Quality Scenario
title: No performance regression
description: A regression against the main baseline fails CI even when the value stays within its budget.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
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
budget table against the same metric of `main`; the rules for the allowed change and for latency
noise sit in [Principle VII](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is
part of the [quality requirements](../sections/10-quality-requirements.md).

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

[^compare-budgets]: scripts/compare-budgets.sh

[^ci-doc]: AGENTS.md, CI

[^tasks-001]: Spec 001, tasks (open task T152)
