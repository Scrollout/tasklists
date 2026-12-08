---
type: Cross-cutting Concept
title: Single Source of Truth
description: Each value, name, query, and text is defined in exactly one place.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-ix
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
  - id: config
    resource: ../../../crates/api/src/config.rs
    title: crates/api/src/config.rs
  - id: spec-006
    resource: ../../../specs/006-arc42-okf-docs/spec.md
    title: Spec 006
---

# Single Source of Truth

Each value, name, query, and text lives in exactly one place.[^constitution-ix] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle IX](../principles/ix-single-source-of-truth.md).

Business limits are named domain constants. The OpenAPI document states the same value, and a test asserts that they match.[^constitution-ix] Runtime configuration loads once at startup into one typed `Config` struct. Defaults live only there.[^constitution-ix] [^config] See [config](../building-blocks/api/config.md) and [domain](../building-blocks/domain.md). The [decision R12 of feature 001](../decisions/001-r12.md) records the configuration design.

This architecture documentation follows the rule: it links to a value instead of copying it.[^spec-006] See [feature 006](../features/006-arc42-okf-docs.md).

[^constitution-ix]: Constitution, Principle IX

[^config]: crates/api/src/config.rs

[^spec-006]: Spec 006
