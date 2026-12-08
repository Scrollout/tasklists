---
type: Building Block
title: api::server
description: Process lifecycle of the API, covering start-up, serving with a header-read timeout, the sweep task, and graceful shutdown.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: server
    resource: ../../../../crates/api/src/server.rs
    title: Module server
  - id: main
    resource: ../../../../crates/api/src/main.rs
    title: Binary entry point
---

# api::server

`run` starts the process in this order: configuration, database, migrations, listener.[^server] It starts the internal metrics listener and a background task that sweeps expired idempotency keys.[^server] On `SIGTERM` it drains open requests within the shutdown grace period.[^server] `serve` and `serve_with_header_timeout` serve a router and limit the time a client takes to send a request head.[^server] `RunError` names why the server stopped.[^server]

The binary `tasklists` calls this module.[^main] The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md).

# Uses

- [`api::config`](config.md) for the settings and defaults.[^server]
- [`api::app`](app.md) for the state and the routers.[^server]
- [`api::telemetry`](telemetry.md) for logging, metrics, and upkeep.[^server]
- [`repository::sweeper`](../repository/sweeper.md) for the sweep task, and [repository](../repository.md) for the database and migrations.[^server]

[^server]: Module server

[^main]: Binary entry point
