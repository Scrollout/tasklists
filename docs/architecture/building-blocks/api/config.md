---
type: Building Block
title: api::config
description: Typed and validated runtime configuration that the API loads once at start from environment variables.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: config
    resource: ../../../../crates/api/src/config.rs
    title: Module config
  - id: research-r12
    resource: ../../../../specs/001-tasklists-tracer/research.md#r12-runtime-configuration-principle-ix
    title: Research 001 R12, Runtime configuration
---

# api::config

`Config` is one struct. It reads environment variables and validates them. A missing or invalid variable gives a `ConfigError` that names the variable.[^config] Defaults live only in this module, so it is the single place that defines them.[^config] Read the defaults in [`config.rs`](../../../../crates/api/src/config.rs).

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [runtime configuration decision](../../decisions/001-r12.md) and [Principle IX](../../principles/ix-single-source-of-truth.md).[^research-r12]

# Uses

- [`api::rate_limit`](rate_limit.md) for `RateLimitSettings`. `Config` builds them.[^config]
- [`repository::sweeper`](../repository/sweeper.md) for `SweepSettings`.[^config]
- The `repository` crate for `DbSettings`, see [repository](../repository.md).[^config]

`Config::variables` lists every variable the module reads. Checks of `compose.yaml` and `.env.example` use that list.[^config]

[^config]: Module config

[^research-r12]: Research 001 R12, Runtime configuration
