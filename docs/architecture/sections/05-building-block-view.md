---
type: arc42 Section
title: 05 Building Block View
description: The level 1 building blocks of Tasklists and the direction of their dependencies.
tags: ["05"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution-iv
    resource: ../../../.specify/memory/constitution.md#iv-layered-architecture
    title: Constitution, Principle IV
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: cargo-workspace
    resource: ../../../Cargo.toml
    title: Workspace manifest
  - id: crates
    resource: ../../../crates
    title: Crates and their manifests
  - id: check-layers
    resource: ../../../scripts/check-layers.sh
    title: Layer check script
  - id: ui
    resource: ../../../ui/package.json
    title: UI package manifest
  - id: migrations
    resource: ../../../crates/repository/migrations
    title: Database migrations
  - id: dockerfile
    resource: ../../../Dockerfile
    title: Dockerfile
---

# Building Block View

# Level 1

The workspace has six crates.[^cargo-workspace] Principle IV names five layers: UI, API,
Features, Domain, and Repository.[^constitution-iv] Each backend layer is one crate: `domain`,
`features`, `repository`, and `api`.[^constitution-iv] Dependencies point inward only.[^constitution-iv]
`scripts/check-layers.sh` checks the rules.[^check-layers]

| Building block  | Responsibility                                                                                                        | Depends on                                               | Source                                      |
| --------------- | --------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- | ------------------------------------------- |
| `domain`        | Entities, value objects, invariants, and repository ports. Pure: no I/O.                                              | None of the workspace crates (`verus-trusted`, optional) | `crates/domain`[^crates]                    |
| `features`      | Use cases, one module per vertical slice (`create_list`, `get_list`, `add_task`, `set_task_status`).                  | `domain`                                                 | `crates/features`[^crates]                  |
| `repository`    | PostgreSQL adapters for the domain ports. The only crate that depends on `sqlx`.                                      | `domain`                                                 | `crates/repository`[^crates]                |
| `api`           | HTTP adapter and composition root. Binary name: `tasklists`.                                                          | `domain`, `features`, `repository`                       | `crates/api`[^crates]                       |
| `testkit`       | Test support only: builders, generators, test clock. Not a layer.                                                     | `domain`                                                 | `crates/testkit`[^crates]                   |
| `verus-trusted` | Standard-library facts the proofs trust without proof. Not linked into the product.                                   | None                                                     | `crates/verus-trusted`[^crates]             |
| UI              | Svelte application: pages for the home and list views, and components for forms and tasks. Calls only the public API. | The API over HTTP                                        | `ui/`[^ui]                                  |
| Database        | PostgreSQL schema. Migrations are embedded at build time, forward-only, and applied at startup.[^constitution-stack]  | None                                                     | `crates/repository/migrations`[^migrations] |
| Container image | Multi-stage build. The runtime stage holds the `tasklists` binary and the built UI.                                   | `api`, UI                                                | `Dockerfile`[^dockerfile]                   |

`scripts/check-layers.sh` checks that `domain`, `features`, `repository`, and `api` do not depend
on `testkit` outside their dev dependencies.[^check-layers]

# Dependency direction

The dependencies point inward, to `domain`:[^constitution-iv]

- The UI calls `api` over HTTP.
- `api` depends on `features`.
- `features` depends on `domain`.
- `repository` depends on `domain`.

`api` also depends on `domain` and `repository`, because it is the composition root.[^crates]

# Level 2

No level 2 building block concepts exist yet. They are added under the building block
directory later. See [Solution Strategy](04-solution-strategy.md) for the reasons behind the
layers and [Runtime View](06-runtime-view.md) for the flow through them.

[^constitution-iv]: Constitution, Principle IV

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^cargo-workspace]: Workspace manifest

[^crates]: Crates and their manifests

[^check-layers]: Layer check script

[^ui]: UI package manifest

[^migrations]: Database migrations

[^dockerfile]: Dockerfile
