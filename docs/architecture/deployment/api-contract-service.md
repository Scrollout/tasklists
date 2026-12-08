---
type: Deployment Node
title: Compose service api-contract
description: The `api-contract` service runs the `api` image with a raised write limit.
tags: ["07"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:01:01Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
  - id: ci
    resource: ../../../.github/workflows/ci.yml
    title: CI workflow
---

# Compose service api-contract

The `api-contract` service is the target of the contract tests.[^compose] It is part of the [deployment view](../sections/07-deployment-view.md). It uses the definition of the [api service](api-service.md) and runs the [API](../building-blocks/api.md) from the [container image](../building-blocks/image.md).[^compose]

# Runtime properties

- Profile `contract` starts it.[^compose]
- It raises the write rate limit through an environment value set in [`compose.yaml`](../../../compose.yaml).[^compose] The raised limit keeps contract tests from hitting the rate limit.[^compose]
- It depends on the [database service](db-service.md).[^compose]
- The [contract service](contract-service.md) waits for its health check and then tests it.[^compose]
- CI gate 7 runs the contract tests on the image of the [CI image job](ci-image-job.md).[^ci]

[^compose]: Compose file

[^ci]: CI workflow
