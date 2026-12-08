---
type: Building Block
title: repository::rows
description: Conversions between stored database rows and domain types.
tags: ["05", repository]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: rows
    resource: ../../../../crates/repository/src/rows.rs
    title: Module rows
---

# repository::rows

The module turns stored rows into domain values. A stored value that breaks a domain rule becomes a decode error, which maps to `StorageUnavailable`.[^rows] `TaskRow` mirrors a task row and converts into a `Task`.[^rows]

The module is crate-private. It is part of the [repository building block](../repository.md) and belongs to the [building block view](../../sections/05-building-block-view.md). [`repository::pg_task_list_repository`](pg_task_list_repository.md) uses it.[^rows]

# Uses

- [`domain::task`](../domain/task.md), [`domain::task_list`](../domain/task_list.md), [`domain::ids`](../domain/ids.md), [`domain::title`](../domain/title.md), and [`domain::time`](../domain/time.md) for the values it builds.[^rows]
- [`domain::errors`](../domain/errors.md) for `InvalidStoredData`.[^rows]

[^rows]: Module rows
