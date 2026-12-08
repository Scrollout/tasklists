---
type: Cross-cutting Concept
title: Health Checks and Shutdown
description: The API reports liveness and readiness and shuts down gracefully on SIGTERM.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: health
    resource: ../../../crates/api/src/routes/health.rs
    title: crates/api/src/routes/health.rs
  - id: server
    resource: ../../../crates/api/src/server.rs
    title: crates/api/src/server.rs
---

# Health Checks and Shutdown

The API exposes `/health/live` and `/health/ready`. Readiness checks the database.[^constitution-viii] The API shuts down gracefully on `SIGTERM` and drains in-flight requests.[^constitution-viii] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle VIII](../principles/viii-container-native-operations.md).

The `health` route module serves both endpoints.[^health] The `server` module handles the shutdown and the `healthcheck` command that the container health check calls.[^server] See [routes](../building-blocks/api/routes.md) and [server](../building-blocks/api/server.md). The decisions for containers are in [decision R13 of feature 001](../decisions/001-r13.md).

[^constitution-viii]: Constitution, Principle VIII

[^health]: crates/api/src/routes/health.rs

[^server]: crates/api/src/server.rs
