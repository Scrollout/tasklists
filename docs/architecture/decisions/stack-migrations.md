---
type: Architecture Decision
title: "Stack: Migrations"
description: The constitution fixes embedded, forward-only migrations that apply at startup.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-x-build-time-compilation
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
  - id: constitution-ix-single-source-of-truth
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
---

# Stack: Migrations

Migrations are embedded in the binary at build time, run forward only, and apply at startup.[^constitution-stack] The constitution table holds the full choice: [Technology Stack and Engineering Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).
The decision is part of the [architecture decisions](../sections/09-architecture-decisions.md).

# Principles

- [Principle X](../principles/x-build-time-compilation.md)[^constitution-x-build-time-compilation]
- [Principle IX](../principles/ix-single-source-of-truth.md)[^constitution-ix-single-source-of-truth]

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-x-build-time-compilation]: Constitution, Principle X

[^constitution-ix-single-source-of-truth]: Constitution, Principle IX
