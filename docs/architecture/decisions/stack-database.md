---
type: Architecture Decision
title: "Stack: Database"
description: The constitution fixes PostgreSQL as the database.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-viii-container-native-operations
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: constitution-vii-resource-efficiency
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
---

# Stack: Database

The system stores data in PostgreSQL.[^constitution-stack] The constitution table holds the full choice: [Technology Stack and Engineering Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).
The decision is part of the [architecture decisions](../sections/09-architecture-decisions.md).

# Principles

- [Principle VIII](../principles/viii-container-native-operations.md)[^constitution-viii-container-native-operations]
- [Principle VII](../principles/vii-resource-efficiency.md)[^constitution-vii-resource-efficiency]

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-viii-container-native-operations]: Constitution, Principle VIII

[^constitution-vii-resource-efficiency]: Constitution, Principle VII
