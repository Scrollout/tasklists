---
type: Building Block
title: domain::errors
description: Error types shared across the domain and its ports.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/errors.rs
    title: Source of the domain::errors module
---

# domain::errors

The module defines the error types of the domain.[^module] They include `StorageUnavailable`, `InvalidId`, `InvalidIdempotencyKey`, `InvalidVersion`, `StaleVersion`, and `InvalidStoredData`.[^module] The [ports](ports.md) module uses `StorageUnavailable`.[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). The [ids](ids.md) module returns `InvalidId` and `InvalidIdempotencyKey`, and the [task](task.md) module returns `InvalidVersion` and `StaleVersion`.[^module]

[^module]: Source of the domain::errors module
