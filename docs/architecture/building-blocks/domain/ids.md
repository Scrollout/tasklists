---
type: Building Block
title: domain::ids
description: Identifier types for lists, tasks, and idempotency keys.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/ids.rs
    title: Source of the domain::ids module
---

# domain::ids

The module defines `ListId`, `TaskId`, and `IdempotencyKey`.[^module] List IDs act as access secrets and are generated outside the domain through a port.[^module] Task IDs are UUIDv7.[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). It uses the errors of [errors](errors.md), and the generator trait lives in [ports](ports.md).[^module]

[^module]: Source of the domain::ids module
