---
type: Cross-cutting Concept
title: Metrics
description: The API exposes Prometheus metrics for request rate, errors, latency, and resident memory.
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

# Metrics

The API exposes Prometheus metrics at `/metrics`. They cover request rate, errors, latency, and resident memory (RSS).[^constitution-viii] The `telemetry` module records the metrics and serves the endpoint.[^telemetry] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle VIII](../principles/viii-container-native-operations.md).

See [telemetry](../building-blocks/api/telemetry.md). The metric labels use the route pattern, so list IDs stay out of metrics.[^telemetry] The decisions for containers are in [decision R13 of feature 001](../decisions/001-r13.md).

[^constitution-viii]: Constitution, Principle VIII

[^telemetry]: crates/api/src/telemetry.rs
