---
type: Cross-cutting Concept
title: Structured Logs
description: The API writes structured JSON logs to stdout and tags each request with a request ID.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: telemetry
    resource: ../../../crates/api/src/telemetry.rs
    title: crates/api/src/telemetry.rs
---

# Structured Logs

Logs are structured JSON on stdout, written with `tracing`. Each request carries a request ID.[^constitution-viii] The `telemetry` module sets up the JSON output and the request ID.[^telemetry] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle VIII](../principles/viii-container-native-operations.md).

See [telemetry](../building-blocks/api/telemetry.md). The telemetry code keeps list IDs out of logs, because they act as access secrets.[^telemetry] The decisions for containers are in [decision R13 of feature 001](../decisions/001-r13.md).

[^constitution-viii]: Constitution, Principle VIII

[^telemetry]: crates/api/src/telemetry.rs
