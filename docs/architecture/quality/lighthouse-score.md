---
type: Quality Scenario
title: UI Lighthouse performance score
description: The UI reaches the Lighthouse performance score that Principle VII sets.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: lighthouserc
    resource: ../../../tests/lighthouse/lighthouserc.json
    title: tests/lighthouse/lighthouserc.json
  - id: justfile
    resource: ../../../justfile
    title: justfile
---

# UI Lighthouse performance score

Stimulus: Lighthouse loads the home page and a list page of the running API. Measure: the
performance score, against the budget in the [Principle VII
table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is part of the [quality
requirements](../sections/10-quality-requirements.md).

# Check

The Lighthouse CI configuration [`lighthouserc.json`](../../../tests/lighthouse/lighthouserc.json)
asserts the minimum score.[^lighthouserc] `just perf-measure` runs it and adds the score to the
summary that the `perf` gate compares.[^justfile]

# Measured on

- Building block: [ui](../building-blocks/ui.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R9, UI architecture](../decisions/001-r9.md),
  [stack: UI images](../decisions/stack-ui-images.md).

[^constitution-vii]: Constitution, Principle VII

[^lighthouserc]: tests/lighthouse/lighthouserc.json

[^justfile]: justfile
