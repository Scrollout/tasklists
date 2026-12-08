---
type: Deployment Node
title: CI image job
description: Gate 6 builds the API image once on a CI runner, checks it, and hands it to gates 7 to 9 by digest.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: ci
    resource: ../../../.github/workflows/ci.yml
    title: CI workflow
  - id: ci-agents
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI section
  - id: constitution-x
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
---

# CI image job

The `image` job is gate 6 of the [CI workflow](../../../.github/workflows/ci.yml).[^ci] It runs on a [CI runner](ci-runner.md) and is part of the [deployment view](../sections/07-deployment-view.md). It builds the [container image](../building-blocks/image.md) from the [build stages](image-build-stages.md), once, and runs the image checks of `just image-check`.[^ci]

# Handoff

- The job pushes the image to the [container registry](container-registry.md) as `ghcr.io/<owner>/<repo>:sha-<git sha>` and records the digest.[^ci-agents][^ci]
- Gates 7, 8, and 9 pull the image by digest and never rebuild it. They set `API_IMAGE`, which `compose.yaml` and the justfile read.[^ci-agents]
- A pull request that cannot push packages, such as a fork or a Dependabot change, passes the image as the `api-image` artifact.[^ci-agents][^ci]
- The job needs write access to packages. The other jobs of the workflow ask for read access at most.[^ci]

The gates that consume the image run the [api-test](api-test-service.md), [api-contract](api-contract-service.md), and [k6](k6-service.md) services. [Principle X](../principles/x-build-time-compilation.md) asks for the single build.[^constitution-x]

[^ci]: CI workflow

[^ci-agents]: AGENTS.md, CI section

[^constitution-x]: Constitution, Principle X
