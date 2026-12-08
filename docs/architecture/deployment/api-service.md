---
type: Deployment Node
title: Compose service api
description: The `api` service runs the Tasklists image as a hardened container.
tags: ["07"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:01:01Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
  - id: dockerfile
    resource: ../../../Dockerfile
    title: Dockerfile
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
---

# Compose service api

The `api` service builds from the `Dockerfile`, or runs the image that `API_IMAGE` names.[^compose] It is part of the [deployment view](../sections/07-deployment-view.md) and runs the [API](../building-blocks/api.md), which serves the built [UI](../building-blocks/ui.md). The [container image](../building-blocks/image.md) holds both.[^dockerfile]

# Runtime properties

- The service shares the hardening of every service in the file.[^compose] The hardening is: read-only root filesystem, no capabilities, no new privileges, a `tmpfs` for `/tmp`.[^compose]
- It runs as a non-root user, with CPU and memory limits and a health check.[^compose] The limits and the health check intervals are defined in [`compose.yaml`](../../../compose.yaml).
- It waits until the [database service](db-service.md) is healthy.[^compose]
- Its settings pass through from `.env`. An unset variable means the default of the [API configuration](../building-blocks/api/config.md).[^compose]
- It reaches the database with `DATABASE_URL`, and the password travels as `PGPASSWORD`.[^compose]
- The metrics listener binds inside the container network. No host port publishes it.[^compose]

# Related nodes

- The service [api-test](api-test-service.md) and the service [api-contract](api-contract-service.md) reuse the same definition with other settings.[^compose]
- CI gates 7 to 9 set `API_IMAGE` to the image of the [CI image job](ci-image-job.md).[^compose]

The rules come from [Principle VIII](../principles/viii-container-native-operations.md).[^constitution-viii] Every runtime component runs as a container.[^constitution-viii] It runs non-root, with a read-only root filesystem, dropped capabilities, and declared limits.[^constitution-viii]

[^compose]: Compose file

[^dockerfile]: Dockerfile

[^constitution-viii]: Constitution, Principle VIII
