---
type: Constitution Principle
title: "VII. Resource Efficiency"
description: Measured budgets and regression gates keep the system lean.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-vii-resource-efficiency
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
---

# VII. Resource Efficiency

The principle sets measured budgets for image size, memory, latency, start time, and UI weight. CI measures them on every pull request and fails on a regression against `main`. Queries are index-backed, and caches are bounded.[^constitution-vii-resource-efficiency] The full text is in [Constitution, Principle VII](../../../.specify/memory/constitution.md#vii-resource-efficiency).

# Related

- [10 Quality Requirements](../sections/10-quality-requirements.md)
- [Stack: Load tests](../decisions/stack-load-tests.md)

[^constitution-vii-resource-efficiency]: Constitution, Principle VII
