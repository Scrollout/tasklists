---
type: Building Block
title: Database
description: PostgreSQL schema, defined by forward-only migrations in the repository crate.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: migrations
    resource: ../../../crates/repository/migrations
    title: Database migrations
  - id: repository-lib
    resource: ../../../crates/repository/src/lib.rs
    title: Source of the repository crate root
---

# Database

The database is a PostgreSQL schema.[^migrations] SQL migration files in `crates/repository/migrations/` define it.[^migrations] The migrations create the task lists, the tasks, and the idempotency keys.[^migrations] The [repository](repository.md) block embeds the migrations at build time and applies them.[^repository-lib] The block belongs to the [building block view](../sections/05-building-block-view.md) and follows [Principle IV](../principles/iv-layered-architecture.md).

# Dependencies

- Depends on no other building block.[^migrations]

[^migrations]: Database migrations

[^repository-lib]: Source of the repository crate root
