---
type: Glossary Term
title: Layer
description: "One of the five parts of the system: UI, API, Features, Domain, Repository."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: constitution-iv
    resource: ../../../.specify/memory/constitution.md#iv-layered-architecture
    title: Constitution, Principle IV
---

# Layer

The system has five layers: UI, API, Features, Domain, and Repository.[^constitution-iv] Dependencies point inward only.[^constitution-iv] Each backend layer is one Cargo crate, so the compiler enforces the boundaries.[^constitution-iv]

Definition: [Constitution, Principle IV](../../../.specify/memory/constitution.md#iv-layered-architecture). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Principle: [IV Layered Architecture](../principles/iv-layered-architecture.md). Building blocks: [ui](../building-blocks/ui.md), [api](../building-blocks/api.md), [features](../building-blocks/features.md), [domain](../building-blocks/domain.md), [repository](../building-blocks/repository.md). Term: [Tracer](tracer.md).

[^constitution-iv]: Constitution, Principle IV
