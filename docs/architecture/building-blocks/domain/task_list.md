---
type: Building Block
title: domain::task_list
description: The task list aggregate, which owns its tasks and enforces list-level rules.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/task_list.rs
    title: Source of the domain::task_list module
---

# domain::task_list

The module defines `TaskList` and `ListFull`.[^module] `TaskList` offers `add_task`, `restore` from stored data, and access to its tasks.[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). It uses [errors](errors.md), [ids](ids.md), [task](task.md), [time](time.md), and [title](title.md).[^module] Its proof statements use [verus_specs](verus_specs.md).[^module]

[^module]: Source of the domain::task_list module
