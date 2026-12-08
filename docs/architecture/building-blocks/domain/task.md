---
type: Building Block
title: domain::task
description: A task, one item in exactly one task list, with its status, version, and position.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/task.rs
    title: Source of the domain::task module
---

# domain::task

The module defines `Task`, `TaskStatus`, `Version`, and `Position`.[^module] `Task::change_status` applies a status change and rejects a stale version.[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). It uses [errors](errors.md), [ids](ids.md), [task_list](task_list.md), [time](time.md), and [title](title.md).[^module] Its proof statements use [verus_specs](verus_specs.md).[^module]

[^module]: Source of the domain::task module
