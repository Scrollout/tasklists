---
type: Building Block
title: api::telemetry
description: Structured JSON logs with a request ID and Prometheus metrics.
tags: ["05", api]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:38Z" }
sources:
  - id: telemetry
    resource: ../../../../crates/api/src/telemetry.rs
    title: Module telemetry
  - id: constitution-viii
    resource: ../../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
---

# api::telemetry

The module installs the JSON log subscriber and the metrics recorder.[^telemetry] `record_metrics` is a middleware that records request count and duration by route and method.[^telemetry] `metrics_endpoint` renders the metrics for the internal listener. `request_span` builds the span that carries the request ID.[^telemetry] A periodic upkeep task keeps histogram memory flat without a scraper.[^telemetry] The metrics cover request rate, errors, latency, and memory.[^telemetry] The bucket bounds and the interval are defined in [`telemetry.rs`](../../../../crates/api/src/telemetry.rs).

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows [Principle VIII](../../principles/viii-container-native-operations.md).[^constitution-viii]

# Used by

[`api::app`](app.md) wires the middleware and the metrics router. [`api::server`](server.md) starts logging and upkeep.[^telemetry]

[^telemetry]: Module telemetry

[^constitution-viii]: Constitution, Principle VIII
