---
type: Building Block
title: repository::sweeper
description: Expiry sweep that deletes idempotency keys older than the retention time, in batches, on a schedule.
tags: ["05", repository]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: sweeper
    resource: ../../../../crates/repository/src/sweeper.rs
    title: Module sweeper
  - id: research-004-r8
    resource: ../../../../specs/004-rust-test-hardening/research.md#r8--sweep-schedule-under-controlled-time-fr-010
    title: Research 004 R8, Sweep schedule under controlled time
  - id: research-r3
    resource: ../../../../specs/001-tasklists-tracer/research.md#r3-duplicate-submissions-fr-015
    title: Research 001 R3, Duplicate submissions
---

# repository::sweeper

`sweep_batch` deletes at most one batch of keys created before a cutoff. `sweep_expired` computes the cutoff from the injected clock and the retention time, then repeats batches until one is not full.[^sweeper] The cutoff is a parameter, so the SQL does not read the time.[^sweeper] `run` calls a sweep job on an interval, first at once. The caller passes the job, so a test can pass an observed job under paused time.[^sweeper] `SweepSettings` holds the retention, the interval, and the batch size. [`api::config`](../api/config.md) defines their defaults.[^sweeper]

The module is public. It is part of the [repository building block](../repository.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [duplicate submissions decision](../../decisions/001-r3.md) and the [sweep schedule decision](../../decisions/004-r8.md).[^research-r3][^research-004-r8]

# Uses

- [`domain::ports`](../domain/ports.md) for `Clock` and [`domain::errors`](../domain/errors.md) for `StorageUnavailable`.[^sweeper]
- The `Database` type of the [repository crate](../repository.md) for its pool.[^sweeper]

# Used by

[`api::server`](../api/server.md) spawns `run` with `sweep_expired`.

[^sweeper]: Module sweeper

[^research-r3]: Research 001 R3, Duplicate submissions

[^research-004-r8]: Research 004 R8, Sweep schedule under controlled time
