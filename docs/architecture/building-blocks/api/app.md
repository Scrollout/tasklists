---
type: Building Block
title: api::app
description: Composition root of the API with the shared application state, the router, and the middleware stack.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: app
    resource: ../../../../crates/api/src/app.rs
    title: Module app
  - id: research-r7
    resource: ../../../../specs/001-tasklists-tracer/research.md#r7-api-shape-and-errors-principle-vi
    title: Research 001 R7, API shape and errors
---

# api::app

`AppState` holds the configuration, the database, the task list repository, the clock, the ID generators, and the rate limiter. Every handler receives it.[^app] `router` builds the public router with the middleware stack and the routes. A second function builds the router of the internal metrics listener.[^app]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). The router follows the [API shape and errors decision](../../decisions/001-r7.md).[^research-r7]

# Uses

The module uses these modules of the same crate:[^app]

- [`api::config`](config.md) for the settings of the stack.
- [`api::rate_limit`](rate_limit.md) for the limiter and its middleware on the API routes.
- [`api::routes`](routes.md) for the handlers.
- [`api::static_files`](static_files.md) for the UI service and its cache and charset middleware.
- [`api::problem`](problem.md) to turn middleware responses into problem bodies.
- [`api::telemetry`](telemetry.md) for the request ID, the span, and the metrics.
- [`api::system`](system.md) for the production clock and ID generators.

The module sets the security response headers. The source holds their values.[^app]

[^app]: Module app

[^research-r7]: Research 001 R7, API shape and errors
