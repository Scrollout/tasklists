---
type: Quality Scenario
title: Database memory limit
description: The PostgreSQL container runs within the memory limit that Principle VII sets.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: compose
    resource: ../../../compose.yaml
    title: compose.yaml
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Spec 001, research R13
---

# Database memory limit

Stimulus: the `db` service runs under Compose. Measure: the memory limit of the container, against
the budget in the [Principle VII table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This
scenario is part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

[`compose.yaml`](../../../compose.yaml) declares the `mem_limit` of the `db` service.[^compose]
Research R13 records the `db` limits and the PostgreSQL settings.[^research-001] No source in the
repository describes a CI step that compares the Compose limit with the budget.

# Measured on

- Building block: [database](../building-blocks/database.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R13, containers and build](../decisions/001-r13.md),
  [stack: database](../decisions/stack-database.md).

[^constitution-vii]: Constitution, Principle VII

[^compose]: compose.yaml

[^research-001]: Spec 001, research R13
