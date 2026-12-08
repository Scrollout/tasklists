---
type: Building Block
title: repository
description: PostgreSQL adapters for the domain ports, the only crate that depends on `sqlx`.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: manifest
    resource: ../../../crates/repository/Cargo.toml
    title: Manifest of the repository crate
  - id: lib
    resource: ../../../crates/repository/src/lib.rs
    title: Source of the repository crate root
  - id: migrations
    resource: ../../../crates/repository/migrations
    title: Database migrations
---

# repository

`repository` implements the domain ports on PostgreSQL.[^lib] It is the only crate that depends on `sqlx`.[^manifest] It builds the connection pool and applies the migrations that are embedded at build time.[^lib] The block belongs to the [building block view](../sections/05-building-block-view.md) and follows [Principle IV](../principles/iv-layered-architecture.md). The schema is the [database](database.md) block.[^migrations]

# Dependencies

- Depends on [domain](domain.md).[^manifest]
- Dev dependency: [testkit](testkit.md), with its `containers` feature.[^manifest]

# Modules

- [repository::idempotency](repository/idempotency.md)
- [repository::pg_task_list_repository](repository/pg_task_list_repository.md)
- [repository::rows](repository/rows.md)
- [repository::sweeper](repository/sweeper.md)

The crate declares these modules.[^lib]

[^manifest]: Manifest of the repository crate

[^lib]: Source of the repository crate root

[^migrations]: Database migrations
