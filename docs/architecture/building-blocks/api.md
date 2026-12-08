---
type: Building Block
title: api
description: HTTP adapter and composition root of Tasklists, built as the `tasklists` binary.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: manifest
    resource: ../../../crates/api/Cargo.toml
    title: Manifest of the api crate
  - id: lib
    resource: ../../../crates/api/src/lib.rs
    title: Source of the api crate root
  - id: check-layers
    resource: ../../../scripts/check-layers.sh
    title: Layer check script
---

# api

`api` maps requests to feature commands and feature results to responses.[^lib] No business rules live here.[^lib] It is the composition root and builds the `tasklists` binary.[^manifest] The block belongs to the [building block view](../sections/05-building-block-view.md) and follows [Principle IV](../principles/iv-layered-architecture.md).

# Dependencies

- Depends on [domain](domain.md).[^manifest]
- Depends on [features](features.md).[^manifest]
- Depends on [repository](repository.md).[^manifest]
- Dev dependency: [testkit](testkit.md), with its `containers` feature.[^manifest]
- `scripts/check-layers.sh` rejects `testkit` as a normal dependency.[^check-layers]

# Modules

- [api::app](api/app.md)
- [api::config](api/config.md)
- [api::dto](api/dto.md)
- [api::extract](api/extract.md)
- [api::problem](api/problem.md)
- [api::problem_types](api/problem_types.md)
- [api::rate_limit](api/rate_limit.md)
- [api::routes](api/routes.md)
- [api::server](api/server.md)
- [api::static_files](api/static_files.md)
- [api::system](api/system.md)
- [api::telemetry](api/telemetry.md)

The crate declares these modules.[^lib]

[^manifest]: Manifest of the api crate

[^lib]: Source of the api crate root

[^check-layers]: Layer check script
