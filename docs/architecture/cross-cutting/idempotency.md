---
type: Cross-cutting Concept
title: Idempotency
description: Repeated writes have the effect of one write, and create requests carry an Idempotency-Key.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-vi
    resource: ../../../.specify/memory/constitution.md#vi-contract-first-api
    title: Constitution, Principle VI
  - id: extract
    resource: ../../../crates/api/src/extract.rs
    title: crates/api/src/extract.rs
  - id: idempotency
    resource: ../../../crates/repository/src/idempotency.rs
    title: crates/repository/src/idempotency.rs
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Research of feature 001
---

# Idempotency

`PUT` and `DELETE` are idempotent. `POST` create accepts an `Idempotency-Key` header.[^constitution-vi] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle VI](../principles/vi-contract-first-api.md).

The `extract` module reads the `Idempotency-Key` header of a write.[^extract] The `idempotency` module of `repository` stores the keys.[^idempotency] See [extract](../building-blocks/api/extract.md) and [idempotency](../building-blocks/repository/idempotency.md). The research of feature 001 records the design for duplicate submissions.[^research-001] See [decision R3 of feature 001](../decisions/001-r3.md).

[^constitution-vi]: Constitution, Principle VI

[^extract]: crates/api/src/extract.rs

[^idempotency]: crates/repository/src/idempotency.rs

[^research-001]: Research of feature 001
