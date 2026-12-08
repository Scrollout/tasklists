---
type: Deployment Node
title: Compose service seed
description: The `seed` service is a one-shot container that loads demo data into the database in the `dev` profile.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
---

# Compose service seed

The `seed` service runs `psql` with the demo SQL file from `crates/repository/seeds`.[^compose] It is part of the [deployment view](../sections/07-deployment-view.md). It loads data into the [database service](db-service.md), which hosts the [database](../building-blocks/database.md).

# Runtime properties

- Profile `dev` starts it, and it never restarts.[^compose]
- It is not part of the migrations and not part of the API image.[^compose]
- It runs hardened, non-root, with CPU and memory limits.[^compose]
- It waits until the database service is healthy.[^compose]

[^compose]: Compose file
