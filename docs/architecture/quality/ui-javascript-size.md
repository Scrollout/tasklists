---
type: Quality Scenario
title: UI initial JavaScript size
description: The initial JavaScript of the UI stays within the gzip size budget of Principle VII.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: check-ui-budget
    resource: ../../../scripts/check-ui-budget.sh
    title: scripts/check-ui-budget.sh
  - id: justfile
    resource: ../../../justfile
    title: justfile
---

# UI initial JavaScript size

Stimulus: the UI build is packaged into the API image. Measure: the gzip size of the initial
JavaScript of the largest page, against the budget in the [Principle VII
table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is part of the [quality
requirements](../sections/10-quality-requirements.md).

# Check

[`scripts/check-ui-budget.sh`](../../../scripts/check-ui-budget.sh) measures the bundle inside the
image as served.[^check-ui-budget] `just perf-measure` passes it the `ui_js_budget_bytes` variable of
the [justfile](../../../justfile).[^justfile]

# Measured on

- Building block: [ui](../building-blocks/ui.md), packaged in the [image](../building-blocks/image.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R9, UI architecture](../decisions/001-r9.md),
  [stack: UI](../decisions/stack-ui.md),
  [stack: UI hosting](../decisions/stack-ui-hosting.md).

[^constitution-vii]: Constitution, Principle VII

[^check-ui-budget]: scripts/check-ui-budget.sh

[^justfile]: justfile
