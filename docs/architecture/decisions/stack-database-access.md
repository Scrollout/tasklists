---
type: Architecture Decision
title: "Stack: Database access"
description: The constitution fixes SQLx with compile-time checked queries for database access.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-ix-single-source-of-truth
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
  - id: constitution-x-build-time-compilation
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
---

# Stack: Database access

The repository crate accesses the database with SQLx and compile-time checked queries.[^constitution-stack] The constitution table holds the full choice: [Technology Stack and Engineering Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).
The decision is part of the [architecture decisions](../sections/09-architecture-decisions.md).

# Principles

- [Principle IX](../principles/ix-single-source-of-truth.md)[^constitution-ix-single-source-of-truth]
- [Principle X](../principles/x-build-time-compilation.md)[^constitution-x-build-time-compilation]

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-ix-single-source-of-truth]: Constitution, Principle IX

[^constitution-x-build-time-compilation]: Constitution, Principle X
