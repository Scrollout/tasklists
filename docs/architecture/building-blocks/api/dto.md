---
type: Building Block
title: api::dto
description: JSON shapes of the API and the encoders that build the responses stored with idempotency keys.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: dto
    resource: ../../../../crates/api/src/dto.rs
    title: Module dto
  - id: openapi
    resource: ../../../../openapi/openapi.yaml
    title: OpenAPI contract
---

# api::dto

The module holds the request and response types. They follow the contract in [`openapi/openapi.yaml`](../../../../openapi/openapi.yaml).[^dto] Request types reject unknown fields. Response types map domain values to JSON.[^dto] The module also holds the `ResponseEncoder` implementations that produce the response body stored with an idempotency key.[^dto]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). The contract-first rule is [Principle VI](../../principles/vi-contract-first-api.md).[^openapi]

# Uses

- [`domain::task`](../domain/task.md) and [`domain::task_list`](../domain/task_list.md) for the values it maps.[^dto]
- [`domain::ports`](../domain/ports.md) for `ResponseEncoder` and `StoredResponse`.[^dto]
- [`domain::time`](../domain/time.md) for `Timestamp`.[^dto]

[^dto]: Module dto

[^openapi]: OpenAPI contract
