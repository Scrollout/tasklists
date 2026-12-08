---
type: Deployment Node
title: Compose service db
description: The `db` service of `compose.yaml` runs PostgreSQL as a hardened container with a named data volume.
tags: ["07"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:47:48Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: migrations
    resource: ../../../crates/repository/migrations
    title: Database migrations
---

# Compose service db

The `db` service runs the official PostgreSQL image, pinned by digest in [`compose.yaml`](../../../compose.yaml).[^compose] It is part of the [deployment view](../sections/07-deployment-view.md) and hosts the [database](../building-blocks/database.md). The API applies the migrations of the database at startup.[^migrations]

# Runtime properties

- It runs as the non-root user of the image, with the same hardening as the other services, CPU and memory limits, and a health check with `pg_isready`.[^compose]
- It stores and checks passwords with only the one method that [`compose.yaml`](../../../compose.yaml) sets.[^compose]
- It takes its password from `POSTGRES_PASSWORD` in `.env` and refuses to start without it.[^compose]
- Its data lives in the named volume `db-data`.[^compose]
- Its server settings (memory and connection limits) are in the `command` list of [`compose.yaml`](../../../compose.yaml).

# Related nodes

- The [api service](api-service.md), the [api-test service](api-test-service.md), and the [api-contract service](api-contract-service.md) wait for its health check and connect to it.[^compose]
- The [seed service](seed-service.md) loads demo data into it.[^compose]

The [Principle VIII](../principles/viii-container-native-operations.md) rules for PostgreSQL are the official `alpine` image, a digest pin, non-root, and declared limits.[^constitution-viii]

[^compose]: Compose file

[^constitution-viii]: Constitution, Principle VIII

[^migrations]: Database migrations
