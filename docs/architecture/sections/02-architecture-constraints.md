---
type: arc42 Section
title: 02 Architecture Constraints
description: Technical and organizational constraints that bound the design of Tasklists.
tags: ["02"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: constitution-x
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
  - id: toolchain
    resource: ../../../rust-toolchain.toml
    title: rust-toolchain.toml
  - id: security
    resource: ../../../SECURITY.md
    title: SECURITY.md
  - id: agents
    resource: ../../../AGENTS.md
    title: AGENTS.md
---

# Technical constraints

| Constraint                                                                                                          | Source                       |
| ------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| The backend is Rust, with Axum on Tokio, SQLx, and PostgreSQL.[^constitution-stack]                                 | Constitution, stack table    |
| The UI is Svelte with SvelteKit and `adapter-static`, in strict TypeScript.[^constitution-stack]                    | Constitution, stack table    |
| The API process serves the static UI bundle. UI and API share one origin.[^constitution-stack]                      | Constitution, stack table    |
| Formal methods are TLA+ with TLC. Code proofs use Verus.[^constitution-stack]                                       | Constitution, stack table    |
| The Rust toolchain is pinned in the toolchain file.[^toolchain]                                                     | `rust-toolchain.toml`        |
| Every runtime component runs as an OCI container. Dev and CI use the same `compose.yaml`.[^constitution-viii]       | Constitution, Principle VIII |
| Containers run as non-root, with a read-only root filesystem and no capabilities.[^constitution-viii]               | Constitution, Principle VIII |
| All compilation and code generation happen during the image build, never at start or request time.[^constitution-x] | Constitution, Principle X    |
| Runtime images hold only release artifacts.[^constitution-x]                                                        | Constitution, Principle X    |
| Editor, pre-commit, and CI report the same findings. Lint config lives in the repository.[^constitution-stack]      | Constitution, tooling parity |

# Organizational constraints

| Constraint                                                                                    | Source                    |
| --------------------------------------------------------------------------------------------- | ------------------------- |
| Work follows the Spec Kit flow: constitution, specify, plan, tasks, implement.[^agents]       | `AGENTS.md`, Workflow     |
| Editors use the repo config only. No personal lint, format, or type-check overrides.[^agents] | `AGENTS.md`, Editor Setup |
| Vulnerable dependencies get a fix within the time frames of the security policy.[^security]   | `SECURITY.md`             |

The time frames are in [the security policy](../../../SECURITY.md#dependency-time-frames).
Related: [solution strategy](04-solution-strategy.md) and [deployment view](07-deployment-view.md).

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^constitution-viii]: Constitution, Principle VIII

[^constitution-x]: Constitution, Principle X

[^toolchain]: rust-toolchain.toml

[^security]: SECURITY.md

[^agents]: AGENTS.md
