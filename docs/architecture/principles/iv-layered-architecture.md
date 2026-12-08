---
type: Constitution Principle
title: "IV. Layered Architecture"
description: Five layers with inward dependencies, enforced at compile time.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-iv-layered-architecture
    resource: ../../../.specify/memory/constitution.md#iv-layered-architecture
    title: Constitution, Principle IV
---

# IV. Layered Architecture

The system has five layers, and dependencies point inward only. Each backend layer is one Cargo crate, so a forbidden dependency fails the build. The domain stays pure, and types make illegal states unrepresentable.[^constitution-iv-layered-architecture] The full text is in [Constitution, Principle IV](../../../.specify/memory/constitution.md#iv-layered-architecture).

# Related

- [05 Building Block View](../sections/05-building-block-view.md)

[^constitution-iv-layered-architecture]: Constitution, Principle IV
