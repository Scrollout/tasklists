---
type: Deployment Node
title: CI runner
description: Each gate of the CI workflow runs as a parallel job on a hosted Ubuntu runner and calls the same `just` recipe as a local run.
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

# CI runner

The [CI workflow](../../../.github/workflows/ci.yml) runs each gate as a parallel job on a hosted Ubuntu runner.[^ci] It is part of the [deployment view](../sections/07-deployment-view.md). Each gate calls the same `just` recipe as a local run.[^ci-agents]

# Jobs

- A `changes` job decides from the path filter which gates run. The decision logic is in `scripts/ci-decide.sh`.[^ci][^ci-agents]
- Gates 1 to 5 and gate 10 run the checks, the tests, the TLA+ models, and the proofs.[^ci] The [tlc service](tlc-service.md) runs the models.
- Gate 6 is the [CI image job](ci-image-job.md).[^ci]
- Gates 7 to 9 pull the image from the [container registry](container-registry.md) and start the Compose services of [api-test](api-test-service.md), [api-contract](api-contract-service.md), and [k6](k6-service.md).[^ci]
- The job `ci-ok` is the single required check. A gate that the path filter skips passes through it.[^ci-agents]
- Gate 9 measures `main` and the pull request on the same runner.[^ci-agents]

Principle VIII asks local development and CI to share one `compose.yaml`; the gates that use Compose do so.[^ci] See [Principle VIII](../principles/viii-container-native-operations.md).

[^ci]: CI workflow

[^ci-agents]: AGENTS.md, CI section
