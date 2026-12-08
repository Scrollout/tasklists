---
type: Quality Scenario
title: API idle memory
description: The API process stays within the idle memory budget of Principle VII after a fresh start.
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
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Spec 001, research R13
---

# API idle memory

Stimulus: the API starts and takes no request. Measure: the resident memory (RSS) of the API
process, against the budget in the [Principle VII table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii]
This scenario is part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

The k6 script [`budgets.js`](../../../tests/load/budgets.js) runs first on a fresh API and reads
the idle RSS from `/metrics` before any load.[^budgets-js] `just perf-measure` starts it, and the
`perf` gate compares the result with the `main` baseline ([no performance
regression](performance-regression.md)).[^justfile] Compose exposes the metrics port to the k6
container only.[^research-001]

# Measured on

- Building block: [api](../building-blocks/api.md), packaged in the [image](../building-blocks/image.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R13, containers and build](../decisions/001-r13.md),
  [stack: load tests](../decisions/stack-load-tests.md).

[^constitution-vii]: Constitution, Principle VII

[^budgets-js]: tests/load/budgets.js

[^justfile]: justfile

[^research-001]: Spec 001, research R13
