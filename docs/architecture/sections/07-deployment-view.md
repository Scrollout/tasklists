---
type: arc42 Section
title: 07 Deployment View
description: The containers, Compose services, CI jobs, and image registry that run and build Tasklists.
tags: ["07"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: compose.yaml
  - id: dockerfile
    resource: ../../../Dockerfile
    title: Dockerfile
  - id: ci
    resource: ../../../.github/workflows/ci.yml
    title: CI workflow
  - id: agents-ci
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Tasks of feature 001
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
---

Every runtime component runs as an OCI container. Local development and CI use the same `compose.yaml`.[^constitution-viii]

# Runtime nodes

| Node  | Runs                                                                                  | Source                   |
| ----- | ------------------------------------------------------------------------------------- | ------------------------ |
| `api` | The API image: one static binary that also serves the UI bundle.                      | [^compose] [^dockerfile] |
| `db`  | The official PostgreSQL Alpine image, pinned by digest, with a named volume for data. | [^compose]               |

- The `api` image has a runtime stage on a minimal base, runs as a non-root user, and exposes one port.[^dockerfile]
- Each service runs non-root with a read-only root filesystem, no capabilities, and CPU and memory limits.[^compose]
- The `api` service waits for a healthy `db`.[^compose]
- The metrics listener is internal. No host port publishes it.[^compose]
- Configuration comes from environment variables. Defaults live only in the API configuration, not in `compose.yaml`.[^compose]

# Compose profiles

| Service                    | Profile        | Runs                                                            | Source     |
| -------------------------- | -------------- | --------------------------------------------------------------- | ---------- |
| `api-test`                 | `test`, `perf` | The API as the E2E and load-test target.                        | [^compose] |
| `seed`                     | `dev`          | One-shot loader of demo data into `db`.                         | [^compose] |
| `api-contract`, `contract` | `contract`     | A dedicated API and the Schemathesis contract tests against it. | [^compose] |
| `k6`                       | `perf`         | k6 load tests against `api-test`.                               | [^compose] |
| `tlc`                      | `tlc`          | The TLA+ model checker (TLC) in a Java runtime container.       | [^compose] |

# Build and CI nodes

| Node                                     | Runs                                                                                    | Source             |
| ---------------------------------------- | --------------------------------------------------------------------------------------- | ------------------ |
| CI runner (Ubuntu)                       | Each gate as a parallel job. Each job calls the same `just` recipe as a local run.      | [^ci] [^agents-ci] |
| Gate 6 job `image`                       | Builds the API image once and pushes it to the `ghcr.io` registry.                      | [^ci] [^agents-ci] |
| Gates 7 to 9 (`contract`, `e2e`, `perf`) | Pull the image by digest and never rebuild it.                                          | [^ci] [^agents-ci] |
| Gate 10 job `verify`                     | Runs the Verus proofs and the planted bugs.                                             | [^ci] [^agents-ci] |
| Job `ci-ok`                              | The one required check. It fails unless each gate passed or the path filter skipped it. | [^ci] [^agents-ci] |

- The `Dockerfile` builds the UI and the Rust binary in separate build stages, then copies both into the runtime stage.[^dockerfile]
- If a pull request cannot push packages (a fork or Dependabot), the image travels as the `api-image` artifact.[^agents-ci]
- Gate 9 also pulls the image of the last successful `main` run to compare budgets.[^agents-ci]

# Related sections

- Building blocks that these nodes run: [building block view](05-building-block-view.md).
- Rules for logs, metrics, and health: [cross-cutting concepts](08-cross-cutting-concepts.md).

TLS termination in front of the API is deferred to deployment (task T142).[^tasks-001]

No source in the repository describes a production host or a hosting provider.

# Deployment node concepts

Each deployment node has its own concept:

- [CI image job](../deployment/ci-image-job.md) - Gate 6 builds the API image once on a CI runner, checks it, and hands it to gates 7 to 9 by digest.
- [CI runner](../deployment/ci-runner.md) - Each gate of the CI workflow runs as a parallel job on a hosted Ubuntu runner and calls the same `just` recipe as a local run.
- [Compose service api](../deployment/api-service.md) - The `api` service of `compose.yaml` runs the Tasklists image as a hardened container that serves the API and the UI.
- [Compose service api-contract](../deployment/api-contract-service.md) - The `api-contract` service runs the same image as `api` with a raised write limit so that contract tests do not hit the rate limit.
- [Compose service api-test](../deployment/api-test-service.md) - The `api-test` service runs the same image as `api` for end-to-end and load tests, with its own rate limit client header.
- [Compose service contract](../deployment/contract-service.md) - The `contract` service runs Schemathesis against `api-contract` to check the API against the OpenAPI file.
- [Compose service db](../deployment/db-service.md) - The `db` service of `compose.yaml` runs PostgreSQL as a hardened container with a named data volume.
- [Compose service k6](../deployment/k6-service.md) - The `k6` service runs the load tests against `api-test` and reads the internal metrics listener.
- [Compose service seed](../deployment/seed-service.md) - The `seed` service is a one-shot container that loads demo data into the database in the `dev` profile.
- [Compose service tlc](../deployment/tlc-service.md) - The `tlc` service runs the TLA+ model checker in a hardened Java container in the `tlc` profile.
- [Container registry](../deployment/container-registry.md) - The GitHub container registry `ghcr.io` stores the image of each CI run under a tag of the git commit.
- [Image build stages](../deployment/image-build-stages.md) - The `Dockerfile` builds the UI and the static Rust binary in separate stages on the build host.
- [Image runtime stage](../deployment/image-runtime-stage.md) - The last `Dockerfile` stage is a distroless non-root image that holds only the `tasklists` binary and the built UI.

[^compose]: compose.yaml

[^dockerfile]: Dockerfile

[^ci]: CI workflow

[^agents-ci]: AGENTS.md, CI

[^constitution-viii]: Constitution, Principle VIII

[^tasks-001]: Tasks of feature 001
