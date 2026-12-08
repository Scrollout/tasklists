---
type: Architecture Decision
title: "Stack: UI hosting"
description: The constitution fixes one origin where the API process serves the UI bundle.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-x-build-time-compilation
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
---

# Stack: UI hosting

The API process serves the static UI bundle, so UI and API share one origin and need no CORS.[^constitution-stack] The constitution table holds the full choice: [Technology Stack and Engineering Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).
The decision is part of the [architecture decisions](../sections/09-architecture-decisions.md).

# Principles

- [Principle X](../principles/x-build-time-compilation.md)[^constitution-x-build-time-compilation]

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-x-build-time-compilation]: Constitution, Principle X
