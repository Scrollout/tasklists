---
type: Deployment Node
title: Container registry
description: The GitHub container registry `ghcr.io` stores the image of each CI run under a tag of the git commit.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: ci
    resource: ../../../.github/workflows/ci.yml
    title: CI workflow
  - id: ci-agents
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI section
---

# Container registry

CI pushes the API image to `ghcr.io/<owner>/<repo>:sha-<git sha>`.[^ci-agents] The registry is part of the [deployment view](../sections/07-deployment-view.md). The [CI image job](ci-image-job.md) pushes to it. The jobs of gates 7 to 9 sign in and pull the image by digest.[^ci]

# Uses

- Gate 9 also pulls the image of the last successful `main` run, to measure the baseline.[^ci-agents]
- If the `main` image cannot be pulled, gate 9 falls back to the `perf-budgets` artifact of that run.[^ci-agents]
- If a pull request cannot push packages, the image travels as the `api-image` artifact and not through the registry.[^ci-agents]
- The registry holds the [container image](../building-blocks/image.md). It runs no building block.

The [CI runner](ci-runner.md) jobs are the only clients that the sources describe.

[^ci]: CI workflow

[^ci-agents]: AGENTS.md, CI section
