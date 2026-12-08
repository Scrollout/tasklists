---
type: Architecture Decision
title: "Stack: Formal methods"
description: The constitution fixes TLA+ with TLC for formal models.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-v-formally-verified-domain
    resource: ../../../.specify/memory/constitution.md#v-formally-verified-domain
    title: Constitution, Principle V
---

# Stack: Formal methods

TLA+ models are checked with TLC, which runs in a container.[^constitution-stack] The constitution table holds the full choice: [Technology Stack and Engineering Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).
The decision is part of the [architecture decisions](../sections/09-architecture-decisions.md).

# Principles

- [Principle V](../principles/v-formally-verified-domain.md)[^constitution-v-formally-verified-domain]

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-v-formally-verified-domain]: Constitution, Principle V
