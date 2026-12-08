---
type: Cross-cutting Concept
title: Formal Models
description: TLA+ models of the domain are checked with TLC, and each invariant traces to a requirement.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-v
    resource: ../../../.specify/memory/constitution.md#v-formally-verified-domain
    title: Constitution, Principle V
  - id: formal
    resource: ../../../formal
    title: formal/
  - id: justfile
    resource: ../../../justfile
    title: justfile
---

# Formal Models

TLA+ models live in `formal/`. Each module has a TLC config of the same base name.[^constitution-v] [^formal] There is one model for each domain. Each invariant traces to a requirement and to a property-based test.[^constitution-v] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle V](../principles/v-formally-verified-domain.md).

The `just` recipes run TLC on the models.[^justfile] See [domain](../building-blocks/domain.md), [decision R11 of feature 001](../decisions/001-r11.md), and [stack decision formal-methods](../decisions/stack-formal-methods.md).

[^constitution-v]: Constitution, Principle V

[^formal]: formal/

[^justfile]: justfile
