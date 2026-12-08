---
type: Quality Scenario
title: API latency
description: The API answers a mixed read and write load within the latency budget of Principle VII on one virtual CPU.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: budgets-js
    resource: ../../../tests/load/budgets.js
    title: tests/load/budgets.js
  - id: compare-budgets
    resource: ../../../scripts/compare-budgets.sh
    title: scripts/compare-budgets.sh
---

# API latency

Stimulus: the k6 load test sends a mixed read and write load to the API on one virtual CPU.
Measure: the p95 and p99 latency, against the budget in the [Principle VII
table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is part of the [quality
requirements](../sections/10-quality-requirements.md).

# Check

The k6 script [`budgets.js`](../../../tests/load/budgets.js) measures the latency after an
unmeasured warm-up.[^budgets-js] [`scripts/compare-budgets.sh`](../../../scripts/compare-budgets.sh)
treats a latency change below the noise floor as noise, as Principle VII says. See [no performance
regression](performance-regression.md).[^compare-budgets]

# Measured on

- Building block: [api](../building-blocks/api.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R14, testing map](../decisions/001-r14.md),
  [stack: load tests](../decisions/stack-load-tests.md).

[^constitution-vii]: Constitution, Principle VII

[^budgets-js]: tests/load/budgets.js

[^compare-budgets]: scripts/compare-budgets.sh
