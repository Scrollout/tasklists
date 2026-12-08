---
type: Quality Scenario
title: API memory under load
description: The API process stays within the memory budget of Principle VII under the k6 load test.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: budgets-js
    resource: ../../../tests/load/budgets.js
    title: tests/load/budgets.js
  - id: justfile
    resource: ../../../justfile
    title: justfile
---

# API memory under load

Stimulus: the k6 load test sends mixed read and write requests to the API. Measure: the RSS of the
API process during that load, against the budget in the [Principle VII
table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is part of the [quality
requirements](../sections/10-quality-requirements.md).

# Check

The k6 script [`budgets.js`](../../../tests/load/budgets.js) reads the RSS from `/metrics` under
load.[^budgets-js] `just perf-measure` runs it, and the `perf` gate compares the result with the
`main` baseline ([no performance regression](performance-regression.md)).[^justfile]

# Measured on

- Building block: [api](../building-blocks/api.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R14, testing map](../decisions/001-r14.md),
  [stack: load tests](../decisions/stack-load-tests.md).

[^constitution-vii]: Constitution, Principle VII

[^budgets-js]: tests/load/budgets.js

[^justfile]: justfile
