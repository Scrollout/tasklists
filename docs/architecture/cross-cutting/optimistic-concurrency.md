---
type: Cross-cutting Concept
title: Optimistic Concurrency
description: Reads return an ETag and writes need an If-Match header, so a stale write is rejected.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-vi
    resource: ../../../.specify/memory/constitution.md#vi-contract-first-api
    title: Constitution, Principle VI
  - id: extract
    resource: ../../../crates/api/src/extract.rs
    title: crates/api/src/extract.rs
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Research of feature 001
---

# Optimistic Concurrency

Updates use optimistic concurrency. Reads return an `ETag`. Writes send `If-Match`.[^constitution-vi] A stale version gets `412 Precondition Failed`. A missing `If-Match` gets `428 Precondition Required`.[^constitution-vi] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle VI](../principles/vi-contract-first-api.md).

The `extract` module reads the `If-Match` header of a write.[^extract] See [extract](../building-blocks/api/extract.md) and [task](../building-blocks/domain/task.md). The research of feature 001 records the design for concurrent status changes.[^research-001] See [decision R4 of feature 001](../decisions/001-r4.md).

[^constitution-vi]: Constitution, Principle VI

[^extract]: crates/api/src/extract.rs

[^research-001]: Research of feature 001
