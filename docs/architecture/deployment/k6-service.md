---
type: Deployment Node
title: Compose service k6
description: The `k6` service runs the load tests against `api-test` and reads the internal metrics listener.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
  - id: ci
    resource: ../../../.github/workflows/ci.yml
    title: CI workflow
---

# Compose service k6

The `k6` service runs the load tests against the [api-test service](api-test-service.md).[^compose] It is part of the [deployment view](../sections/07-deployment-view.md) and tests the [API](../building-blocks/api.md).

# Runtime properties

- Profile `perf` starts it.[^compose]
- It runs hardened, non-root, with CPU and memory limits.[^compose]
- It mounts the load test scripts and the OpenAPI file read-only.[^compose]
- It reads the API on the base URL and the internal metrics URL that `compose.yaml` sets. No host port publishes the metrics listener.[^compose]
- CI gate 9 runs it, and compares the budgets of the pull request with those of `main`.[^ci]

[^compose]: Compose file

[^ci]: CI workflow
