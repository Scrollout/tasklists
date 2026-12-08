---
type: Building Block
title: api::rate_limit
description: Per-client sliding-window rate limit on write requests, with bounded memory and an injected clock.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: rate-limit
    resource: ../../../../crates/api/src/rate_limit.rs
    title: Module rate_limit
  - id: config
    resource: ../../../../crates/api/src/config.rs
    title: Module config
  - id: research-r5
    resource: ../../../../specs/001-tasklists-tracer/research.md#r5-rate-limit-fr-024-sc-008
    title: Research 001 R5, Rate limit
---

# api::rate_limit

`RateLimiter` keeps the times of the accepted writes of each client. A write passes while fewer than the allowed number fall inside the window.[^rate-limit] The limiter tracks a bounded number of clients. It sweeps idle clients and evicts the least recently active client when the table is full.[^rate-limit] Time comes from the injected clock, so tests need no sleeps.[^rate-limit]

`middleware` applies the limit to write requests. A rejected request gets a problem response.[^rate-limit] The limit values and their defaults are defined in [`config.rs`](../../../../crates/api/src/config.rs).[^config]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [rate limit decision](../../decisions/001-r5.md).[^research-r5]

# Uses

- [`api::app`](app.md) for `AppState`.[^rate-limit]
- [`api::problem`](problem.md) and [`api::problem_types`](problem_types.md) for the rejection.[^rate-limit]
- [`domain::ports`](../domain/ports.md) for `Clock` and [`domain::time`](../domain/time.md) for `Timestamp`.[^rate-limit]

[^rate-limit]: Module rate_limit

[^config]: Module config

[^research-r5]: Research 001 R5, Rate limit
