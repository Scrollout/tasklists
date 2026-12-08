---
type: Building Block
title: api::system
description: Production implementations of the domain clock and ID generator ports.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: system
    resource: ../../../../crates/api/src/system.rs
    title: Module system
---

# api::system

`SystemClock` reads the system time and truncates it to microseconds, so stored and returned times are equal.[^system] `RandomListIds` generates list IDs from the operating system random source.[^system] `TimeOrderedTaskIds` generates time-ordered task IDs.[^system]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It implements ports of the [domain](../domain/ports.md) and is used by [`api::app`](app.md).[^system] The types come from [`domain::ids`](../domain/ids.md) and [`domain::time`](../domain/time.md).[^system]

[^system]: Module system
