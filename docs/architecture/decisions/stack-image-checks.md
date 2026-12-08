---
type: Architecture Decision
title: "Stack: Image checks"
description: The constitution fixes Trivy and container-structure-test as image checks.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-viii-container-native-operations
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: constitution-x-build-time-compilation
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
---

# Stack: Image checks

Image checks use Trivy and container-structure-test.[^constitution-stack] The constitution table holds the full choice: [Technology Stack and Engineering Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).
The decision is part of the [architecture decisions](../sections/09-architecture-decisions.md).

# Principles

- [Principle VIII](../principles/viii-container-native-operations.md)[^constitution-viii-container-native-operations]
- [Principle X](../principles/x-build-time-compilation.md)[^constitution-x-build-time-compilation]

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-viii-container-native-operations]: Constitution, Principle VIII

[^constitution-x-build-time-compilation]: Constitution, Principle X
