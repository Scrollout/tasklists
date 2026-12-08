---
type: Building Block
title: api::routes
description: HTTP handlers that map requests to feature commands and feature results to responses.
tags: ["05", api]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:55:50Z" }
sources:
  - id: routes-mod
    resource: ../../../../crates/api/src/routes/mod.rs
    title: Module routes
  - id: routes-lists
    resource: ../../../../crates/api/src/routes/lists.rs
    title: Module routes::lists
  - id: routes-tasks
    resource: ../../../../crates/api/src/routes/tasks.rs
    title: Module routes::tasks
  - id: routes-health
    resource: ../../../../crates/api/src/routes/health.rs
    title: Module routes::health
  - id: openapi
    resource: ../../../../openapi/openapi.yaml
    title: OpenAPI contract
  - id: research-r7
    resource: ../../../../specs/001-tasklists-tracer/research.md#r7-api-shape-and-errors-principle-vi
    title: Research 001 R7, API shape and errors
---

# api::routes

The `routes` folder holds one module and three submodules.[^routes-mod] `lists` handles the create and get operations of lists.[^routes-lists] `tasks` handles the add and status-change operations of tasks.[^routes-tasks] `health` handles the live and ready probes. The ready probe asks the database.[^routes-health] The paths and operations are defined in [`openapi/openapi.yaml`](../../../../openapi/openapi.yaml).[^openapi]

The parent module holds helpers shared by the handlers.[^routes-mod] Two helpers are problem builders for title and path ID errors and a JSON response builder.[^routes-mod] Two more are a replay of a stored response and the fallback handlers for unknown routes and wrong methods.[^routes-mod] Handlers call feature commands and hold no business rules.[^routes-lists]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [API shape and errors decision](../../decisions/001-r7.md) and [Principle VI](../../principles/vi-contract-first-api.md).[^research-r7]

# Uses

- [`api::app`](app.md) for `AppState`.[^routes-lists]
- [`api::dto`](dto.md) for the JSON shapes and encoders.[^routes-lists]
- [`api::extract`](extract.md) for write requests.[^routes-tasks]
- [`api::problem`](problem.md) and [`api::problem_types`](problem_types.md) for errors.[^routes-mod]
- The `features` crate for the use cases, see [features](../features.md).[^routes-lists]
- [`domain::ports`](../domain/ports.md), [`domain::ids`](../domain/ids.md), and [`domain::title`](../domain/title.md) for ports, IDs, and title errors.[^routes-mod]

[^routes-mod]: Module routes

[^routes-lists]: Module routes::lists

[^routes-tasks]: Module routes::tasks

[^routes-health]: Module routes::health

[^openapi]: OpenAPI contract

[^research-r7]: Research 001 R7, API shape and errors
