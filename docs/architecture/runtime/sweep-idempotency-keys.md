---
type: Runtime Scenario
title: Sweep expired idempotency keys
description: A background task in the API deletes idempotency keys that are older than the retention time, one batch at a time.
tags: ["06", "001"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: sweeper
    resource: ../../../crates/repository/src/sweeper.rs
    title: Idempotency sweeper
  - id: server
    resource: ../../../crates/api/src/server.rs
    title: API server start
  - id: idempotency
    resource: ../../../crates/repository/src/idempotency.rs
    title: Idempotency claim
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Feature 001 research
  - id: config
    resource: ../../../crates/api/src/config.rs
    title: API configuration
---

# Sweep expired idempotency keys

The API keeps one row per idempotency key so a repeated write returns the stored response.[^idempotency] A sweep removes rows after their retention time. The sweep is part of the [runtime view](../sections/06-runtime-view.md) and of [feature 001](../features/001-tasklists-tracer.md). The retention, the interval, and the batch size come from [API configuration](../building-blocks/api/config.md), which defines their defaults.[^config]

# Steps

| Step | Where                                               | What happens                                                                                                                                                 |
| ---- | --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1    | [API server](../building-blocks/api/server.md)      | At start, after migrations, the API spawns the sweeper loop with the settings of its configuration.[^server]                                                 |
| 2    | [Sweeper](../building-blocks/repository/sweeper.md) | `run` ticks at the interval. The first run starts at once. A missed tick is delayed, not repeated.[^sweeper]                                                 |
| 3    | Sweeper                                             | `sweep_expired` takes the cutoff as the clock time minus the retention. The injected clock supplies the time, and the cutoff is a query parameter.[^sweeper] |
| 4    | Sweeper                                             | `sweep_batch` deletes at most one batch of keys created before the cutoff and returns the count.[^sweeper]                                                   |
| 5    | Sweeper                                             | If a batch deletes a full batch, the loop runs another. A short batch ends the sweep.[^sweeper]                                                              |
| 6    | API server                                          | A failed sweep leaves its keys for the next tick. `sweep_batch` logs the cause.[^server][^sweeper]                                                           |

# Interaction with writes

A write that meets a key row deleted by the sweep meanwhile counts as a new request, and the claim runs once more.[^idempotency] The [repository idempotency module](../building-blocks/repository/idempotency.md) holds this rule. The [database](../building-blocks/database.md) holds the key rows. The key design is [research R3 of feature 001](../decisions/001-r3.md).[^research-001]

[^sweeper]: Idempotency sweeper

[^server]: API server start

[^idempotency]: Idempotency claim

[^research-001]: Feature 001 research

[^config]: API configuration
