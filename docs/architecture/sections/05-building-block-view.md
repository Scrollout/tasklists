---
type: arc42 Section
title: 05 Building Block View
description: The level 1 building blocks of Tasklists and the direction of their dependencies.
tags: ["05"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:02:48Z" }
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

The level 2 building blocks are the modules of `domain`, `api`, and `repository`.[^crates]
The list below links each of them. See [Solution Strategy](04-solution-strategy.md) for the reasons behind the
layers and [Runtime View](06-runtime-view.md) for the flow through them.

# Building block concepts

Each building block has its own concept. Level 1:

- [api](../building-blocks/api.md) - HTTP adapter and composition root of Tasklists, built as the `tasklists` binary.
- [Container image](../building-blocks/image.md) - Multi-stage build of the `tasklists` binary and the built UI into one runtime image.
- [Database](../building-blocks/database.md) - PostgreSQL schema, defined by forward-only migrations in the repository crate.
- [domain](../building-blocks/domain.md) - Entities, value objects, invariants, and repository ports, pure and free of I/O.
- [features](../building-blocks/features.md) - Tasklists use cases, one module per vertical slice, depending on the domain only.
- [repository](../building-blocks/repository.md) - PostgreSQL adapters for the domain ports, the only crate that depends on `sqlx`.
- [testkit](../building-blocks/testkit.md) - Test support only, with builders, generators, a fixed clock, and sequential IDs.
- [UI](../building-blocks/ui.md) - Svelte application with pages and components that calls only the public API.
- [verus-trusted](../building-blocks/verus-trusted.md) - Standard-library facts that the Verus proofs trust without proof, not linked into the product.

Level 2 of `domain`:

- [domain::errors](../building-blocks/domain/errors.md) - Error types shared across the domain and its ports.
- [domain::ids](../building-blocks/domain/ids.md) - Identifier types for lists, tasks, and idempotency keys.
- [domain::ports](../building-blocks/domain/ports.md) - Traits that the domain needs from the outside world, implemented by adapters.
- [domain::task](../building-blocks/domain/task.md) - A task, one item in exactly one task list, with its status, version, and position.
- [domain::task_list](../building-blocks/domain/task_list.md) - The task list aggregate, which owns its tasks and enforces list-level rules.
- [domain::time](../building-blocks/domain/time.md) - Points in time, always in UTC.
- [domain::title](../building-blocks/domain/title.md) - List and task titles, trimmed and counted in grapheme clusters.
- [domain::verus_specs](../building-blocks/domain/verus_specs.md) - Spec-side statements for the Verus proofs, compiled only under the Verus run.

Level 2 of `api`:

- [api::app](../building-blocks/api/app.md) - Composition root of the API with the shared application state, the router, and the middleware stack.
- [api::config](../building-blocks/api/config.md) - Typed and validated runtime configuration that the API loads once at start from environment variables.
- [api::dto](../building-blocks/api/dto.md) - JSON shapes of the API and the encoders that build the responses stored with idempotency keys.
- [api::extract](../building-blocks/api/extract.md) - Request extractors for write requests, covering the idempotency key, the version precondition, the JSON body, and the request fingerprint.
- [api::problem](../building-blocks/api/problem.md) - RFC 9457 problem details built as problem JSON responses, with a middleware for bodies that other layers produce.
- [api::problem_types](../building-blocks/api/problem_types.md) - The single source of every problem type identifier, with its title and HTTP status.
- [api::rate_limit](../building-blocks/api/rate_limit.md) - Per-client sliding-window rate limit on write requests, with bounded memory and an injected clock.
- [api::routes](../building-blocks/api/routes.md) - HTTP handlers that map requests to feature commands and feature results to responses.
- [api::server](../building-blocks/api/server.md) - Process lifecycle of the API, covering start-up, serving with a header-read timeout, the sweep task, and graceful shutdown.
- [api::static_files](../building-blocks/api/static_files.md) - Serves the prebuilt UI with precompressed files, a single-page-app fallback, path guards, and cache headers by path.
- [api::system](../building-blocks/api/system.md) - Production implementations of the domain clock and ID generator ports.
- [api::telemetry](../building-blocks/api/telemetry.md) - Structured JSON logs with a request ID per request and Prometheus metrics for request rate, errors, latency, and memory.

Level 2 of `repository`:

- [repository::idempotency](../building-blocks/repository/idempotency.md) - Claims, replays, and completes idempotency keys inside the write transaction.
- [repository::pg_task_list_repository](../building-blocks/repository/pg_task_list_repository.md) - The task list repository port on PostgreSQL, with one transaction per use case.
- [repository::rows](../building-blocks/repository/rows.md) - Conversions between stored database rows and domain types.
- [repository::sweeper](../building-blocks/repository/sweeper.md) - Expiry sweep that deletes idempotency keys older than the retention time, in batches, on a schedule.

[^constitution-iv]: Constitution, Principle IV

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^cargo-workspace]: Workspace manifest

[^crates]: Crates and their manifests

[^check-layers]: Layer check script

[^ui]: UI package manifest

[^migrations]: Database migrations

[^dockerfile]: Dockerfile
