---
type: Building Block
title: api::extract
description: Request extractors for write requests, covering the idempotency key, the version precondition, the JSON body, and the request fingerprint.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: extract
    resource: ../../../../crates/api/src/extract.rs
    title: Module extract
  - id: research-r3
    resource: ../../../../specs/001-tasklists-tracer/research.md#r3-duplicate-submissions-fr-015
    title: Research 001 R3, Duplicate submissions
---

# api::extract

The module reads the `Idempotency-Key` and `If-Match` headers and the JSON body of a write request. It builds a `Write` value with the key, the parsed body, and the request fingerprint.[^extract] A bad header or body returns a problem.[^extract] The extractor for path IDs lives here too.[^extract]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It supports the [duplicate submissions decision](../../decisions/001-r3.md).[^research-r3]

# Uses

- [`api::problem`](problem.md) and [`api::problem_types`](problem_types.md) for the error responses.[^extract]
- [`domain::ids`](../domain/ids.md) for `IdempotencyKey` and [`domain::task`](../domain/task.md) for `Version`.[^extract]
- [`domain::ports`](../domain/ports.md) for `RequestFingerprint`.[^extract]

[^extract]: Module extract

[^research-r3]: Research 001 R3, Duplicate submissions
