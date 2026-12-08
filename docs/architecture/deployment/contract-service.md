---
type: Deployment Node
title: Compose service contract
description: The `contract` service runs Schemathesis against `api-contract` to check the API against the OpenAPI file.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
  - id: openapi
    resource: ../../../openapi/openapi.yaml
    title: OpenAPI contract
---

# Compose service contract

The `contract` service runs the Schemathesis image against the [api-contract service](api-contract-service.md).[^compose] It is part of the [deployment view](../sections/07-deployment-view.md). It checks the [API](../building-blocks/api.md) against the [OpenAPI contract](../../../openapi/openapi.yaml).[^openapi]

# Runtime properties

- Profile `contract` starts it.[^compose]
- It runs hardened, non-root, with CPU and memory limits.[^compose]
- It mounts the `openapi` directory and the contract test directory read-only.[^compose]
- It waits until `api-contract` is healthy.[^compose]

[^compose]: Compose file

[^openapi]: OpenAPI contract
