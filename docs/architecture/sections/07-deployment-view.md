---
type: arc42 Section
title: Deployment View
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

## Runtime nodes

| Node  | Runs                                                                                  | Source                   |
| ----- | ------------------------------------------------------------------------------------- | ------------------------ |
| `api` | The API image: one static binary that also serves the UI bundle.                      | [^compose] [^dockerfile] |
| `db`  | The official PostgreSQL Alpine image, pinned by digest, with a named volume for data. | [^compose]               |

- The `api` image has a runtime stage on a minimal base, runs as a non-root user, and exposes one port.[^dockerfile]
- Each service runs non-root with a read-only root filesystem, no capabilities, and CPU and memory limits.[^compose]
- The `api` service waits for a healthy `db`.[^compose]
- The metrics listener is internal. No host port publishes it.[^compose]
- Configuration comes from environment variables. Defaults live only in the API configuration, not in `compose.yaml`.[^compose]

## Compose profiles

| Service                    | Profile        | Runs                                                            | Source     |
| -------------------------- | -------------- | --------------------------------------------------------------- | ---------- |
| `api-test`                 | `test`, `perf` | The API as the E2E and load-test target.                        | [^compose] |
| `seed`                     | `dev`          | One-shot loader of demo data into `db`.                         | [^compose] |
| `api-contract`, `contract` | `contract`     | A dedicated API and the Schemathesis contract tests against it. | [^compose] |
| `k6`                       | `perf`         | k6 load tests against `api-test`.                               | [^compose] |
| `tlc`                      | `tlc`          | The TLA+ model checker (TLC) in a Java runtime container.       | [^compose] |

## Build and CI nodes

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

## Related sections

- Building blocks that these nodes run: [building block view](05-building-block-view.md).
- Rules for logs, metrics, and health: [cross-cutting concepts](08-cross-cutting-concepts.md).

TLS termination in front of the API is deferred to deployment (task T142).[^tasks-001]

No source in the repository describes a production host or a hosting provider.

[^compose]: compose.yaml

[^dockerfile]: Dockerfile

[^ci]: CI workflow

[^agents-ci]: AGENTS.md, CI

[^constitution-viii]: Constitution, Principle VIII

[^tasks-001]: Tasks of feature 001
