---
type: Deployment Node
title: Compose service api-test
description: The `api-test` service runs the `api` image for end-to-end and load tests.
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

# Compose service api-test

The `api-test` service is the target of the end-to-end tests and the load tests.[^compose] It is part of the [deployment view](../sections/07-deployment-view.md). It uses the definition of the [api service](api-service.md) and runs the [API](../building-blocks/api.md) from the [container image](../building-blocks/image.md).[^compose]

# Runtime properties

- Profiles `test` and `perf` start it.[^compose]
- It trusts `X-Forwarded-For` as the client address header, so each test has its own rate limit.[^compose]
- It depends on the [database service](db-service.md).[^compose]
- The [k6 service](k6-service.md) calls it over the container network.[^compose]
- CI gate 8 runs the end-to-end tests against it.[^ci] Gate 9 runs the load tests against it.[^ci] Both gates use the image of the [CI image job](ci-image-job.md).[^ci]

[^compose]: Compose file

[^ci]: CI workflow
