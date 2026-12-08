---
type: Building Block
title: domain::title
description: List and task titles, trimmed and counted in grapheme clusters.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/title.rs
    title: Source of the domain::title module
---

# domain::title

The module defines `ListTitle`, `TaskTitle`, and `TitleError`.[^module] A title is trimmed with Unicode whitespace rules, then counted in extended grapheme clusters.[^module] The limits live in the module source: see [its definitions](../../../../crates/domain/src/title.rs).[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). The [task_list](task_list.md) and [task](task.md) modules use the titles.[^module]

[^module]: Source of the domain::title module
