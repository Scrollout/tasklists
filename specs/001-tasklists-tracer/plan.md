# Implementation Plan: Tasklists Tracer

**Branch**: `001-tasklists-tracer` | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-tasklists-tracer/spec.md`

## Summary

Build the first end-to-end slice of the Tasklists Demo: create a list, add a task, see it after
reload (P1); mark tasks done or open with conflict detection (P2); return to recent lists from
the home page (P3).

**Approach**:

- One Rust API process (Axum) serves the JSON API under `/api/v1` and the prebuilt Svelte UI
  at `/`. PostgreSQL 18 stores lists, tasks, and idempotency keys.
- Backend layers are four Cargo crates: `domain` → `features` → `repository` / `api`.
- Concurrency is handled in the database: a list row lock serializes adds (positions and the
  100-task limit), and a version compare-and-set rejects stale status changes. A TLA+ model
  checks both (TLC: 235,712 states, no violations).
- Every write carries an `Idempotency-Key` stored in the same transaction, so duplicate
  submissions store once.
- A per-address sliding-window limiter (30 writes in 60 s) runs in process.
- List IDs are random UUIDv4, so addresses cannot be guessed.

Design decisions: [research.md](research.md). Data and invariants: [data-model.md](data-model.md).
API: [contracts/openapi.yaml](contracts/openapi.yaml). Run guide: [quickstart.md](quickstart.md).

## Technical Context

**Language/Version**: Rust stable, edition 2024 (pinned in `rust-toolchain.toml`);
TypeScript 5 (strict) with Svelte 5; Node LTS for the UI build only (pinned in `engines`)

**Primary Dependencies**:

- API: `axum` 0.8, `tokio` 1, `tower-http` 0.6 (static files, request ID, timeouts, body limit),
  `serde` 1, `uuid` 1 (v4, v7), `unicode-segmentation` 1, `sha2`, `tracing` +
  `tracing-subscriber` (JSON), `metrics` + `metrics-exporter-prometheus`
- Repository: `sqlx` 0.8 (PostgreSQL, compile-time checked queries, offline metadata)
- UI: SvelteKit 2 (`adapter-static`), Paraglide JS 2, `openapi-typescript`, `openapi-fetch`
- Exact versions are pinned in `Cargo.lock` and `ui/package-lock.json` by the first
  implementation task

**Storage**: PostgreSQL 18 (`postgres:18-alpine`); browser `localStorage` for "Your lists" only

**Testing**: `cargo-nextest`, `proptest`, `testcontainers`, `cargo-llvm-cov`, `cargo-mutants`,
Vitest + Testing Library, Playwright + `axe-core`, Schemathesis, k6, TLC (see research R14)

**Target Platform**: Linux containers (`linux/amd64`; `linux/arm64` builds from the same
Dockerfile); evergreen desktop and mobile browsers

**Project Type**: Web application: one API service serving its own static UI, plus a database

**Performance Goals**:

- 500 req/s mixed read/write on 1 vCPU, p95 ≤ 25 ms, p99 ≤ 100 ms (constitution VII)
- 95% of task additions visible ≤ 1 s with 50 concurrent users (SC-002)
- API start → ready ≤ 1 s

**Constraints**:

- API image ≤ 25 MB; idle RSS ≤ 30 MiB; ≤ 64 MiB under load; UI initial JS ≤ 50 KB gzip;
  PostgreSQL ≤ 256 MiB
- One API replica: the rate limiter keeps its state in process (research R5)
- No sign-in; list IDs are the only access control (FR-021, FR-022)
- No runtime compilation or code generation (constitution X)

**Scale/Scope**: demo scale: tested with 10,000 lists (SC-007), 100 tasks per list,
50 concurrent users; 2 pages (home, list); 4 API operations + 2 health endpoints

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution v3.3.4. Result before research: **pass**. Result after design: **pass**.
No deviations.

### Required per-feature confirmations (Development Workflow & Quality Gates)

| Check | Result | Evidence |
|-------|--------|----------|
| P1 is an end-to-end tracer through UI → API → Features → Domain → Repository | Pass | US1: browser form → `POST /lists`, `POST /lists/{id}/tasks`, `GET /lists/{id}` → `create_list`, `add_task`, `get_list` → `TaskList`, `Task` → PostgreSQL |
| Every FR, edge case, and P1 fault traces to a test | Pass | Spec maps each FR to a scenario and each edge case to an FR; [quickstart.md](quickstart.md#5-automated-validation) maps scenarios to test suites; `/speckit-tasks` assigns one test per scenario |
| Layer and crate dependencies follow Principle IV | Pass | [Project Structure](#project-structure); `domain` has no I/O or framework crates |
| TLA+ model present | Pass | [formal/Tasklists.tla](formal/Tasklists.tla), [formal/Tasklists.cfg](formal/Tasklists.cfg); TLC: 235,712 distinct states, no violations |
| OpenAPI contract covers every endpoint and error | Pass | [contracts/openapi.yaml](contracts/openapi.yaml): 4 operations, 11 problem types; Spectral `spectral:oas`: 0 errors |
| Resource budgets unchanged | Pass | No budget changes |
| Principle IX followed for SQL, limits, config, UI text, error IDs | Pass | See IX below |
| Every artifact produced at image build time | Pass | See X below |

### Principles

| Principle | Result | How this plan complies |
|-----------|--------|------------------------|
| I. Tracer-First | Pass | P1 builds every layer once; P2 and P3 extend the same pages, crates, and tables |
| II. Traceable Requirements | Pass | 29 FRs, all with scenarios; every P1 fault (invalid input, not found, save and load failures, duplicates, concurrent adds, full list, rate limit) has an **If** … **then** FR |
| III. Test-First | Pass | One test level per layer (research R14); acceptance tests named after scenarios; clocks and ID generators injected |
| IV. Layered Architecture | Pass | Crates `domain`, `features`, `repository`, `api`, plus `testkit` (test-only, dev-dependency; checked by `scripts/check-layers.sh`); UI uses only the public API; newtypes for IDs, titles, versions |
| Standards: IDs | Pass | Task IDs UUIDv7 (default); list IDs UUIDv4, because list addresses act as access secrets (FR-022, research R1) |
| V. Formally Verified Domain | Pass | Model written in this plan; invariants I1–I8 each map to an FR and a property test in the domain or, for storage invariants (I4–I6), the repository ([data-model.md](data-model.md#invariants)); 2 clients; bounded constants; deadlock checking on |
| VI. Contract-First API | Pass | `/api/v1`; RFC 9457 problems; `ETag` on read, `If-Match` on status write, `412`/`428`; `Idempotency-Key` on every write; unknown fields rejected; generated UI client. No collection endpoint exists: a list's tasks are embedded and capped at 100 (`maxItems`), so cursor pagination does not apply |
| VII. Resource Efficiency | Pass | Row lock instead of serializable retries; in-process limiter bounded to 10,000 clients (≈ 2.4 MB); index-backed queries only; release profile per constitution; precompressed static files |
| VIII. Container-Native | Pass | All services, including `db` and profile tools, run non-root with a read-only root filesystem, `cap_drop: ALL`, CPU and memory limits, and digest-pinned images; API image is distroless static; health and metrics endpoints, `SIGTERM` drain ≤ 10 s, health check through the binary (no shell) |
| IX. Single Source of Truth | Pass | SQL only in `crates/repository/queries/*.sql` (product) and `crates/repository/tests/queries/*.sql` (tests); limits as domain constants mirrored in OpenAPI (`x-max-graphemes`, `maxItems`) and checked by a test; one `Config` struct (research R12); Paraglide catalog; problem types in `api::problem_types`; seeds in dev profile only |
| X. Build-Time Compilation | Pass | Multi-stage Dockerfile (research R13); `SQLX_OFFLINE=true`; migrations embedded; UI, client, limits, and pseudo-locale generated in the build stage; precompressed assets built at build time |

## Project Structure

### Documentation (this feature)

```text
specs/001-tasklists-tracer/
├── spec.md              # Feature specification (clarified)
├── plan.md              # This file
├── research.md          # Phase 0: design decisions R1–R14
├── data-model.md        # Phase 1: entities, invariants, tables, browser storage
├── quickstart.md        # Phase 1: run and validation guide
├── contracts/
│   └── openapi.yaml     # Phase 1: API contract (design record)
├── formal/
│   ├── Tasklists.tla    # Phase 1: TLA+ model (Principle V)
│   └── Tasklists.cfg    # TLC configuration
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 (/speckit-tasks; not created by /speckit-plan)
```

### Source Code (repository root)

```text
Cargo.toml                     # workspace; release profile per constitution VII
rust-toolchain.toml
deny.toml                      # licenses, advisories, bans: sqlx only in repository
clippy.toml  rustfmt.toml  .sqlfluff  .spectral.yaml  .hadolint.yaml  .editorconfig
justfile                       # lint, test, tlc, e2e, perf, generate, up, down …
lefthook.yml  commitlint.config.mjs  .gitleaks.toml
Dockerfile  .dockerignore  compose.yaml  .env.example

openapi/
└── openapi.yaml               # living contract; starts as a copy of this feature's contract

crates/
├── domain/                    # no I/O, no async, no framework
│   ├── src/
│   │   ├── lib.rs
│   │   ├── ids.rs             # ListId (v4), TaskId (v7), IdempotencyKey
│   │   ├── title.rs           # ListTitle, TaskTitle, grapheme rules, MAX_GRAPHEMES
│   │   ├── task_list.rs       # TaskList, MAX_TASKS, add_task, can_add
│   │   ├── task.rs            # Task, TaskStatus, Version, change_status
│   │   ├── ports.rs           # TaskListRepository, Clock, ListIdGenerator, TaskIdGenerator
│   │   └── errors.rs
│   └── tests/properties.rs    # proptest: I1–I9
├── features/                  # depends on domain only
│   ├── src/
│   │   ├── lib.rs
│   │   ├── create_list.rs
│   │   ├── get_list.rs
│   │   ├── add_task.rs
│   │   ├── set_task_status.rs
│   │   └── testing.rs         # in-memory repository fake (cfg(test) + feature "testing")
│   └── tests/                 # use-case tests per feature module
├── repository/                # PostgreSQL adapter; the only crate using sqlx
│   ├── src/
│   │   ├── lib.rs
│   │   ├── pg_task_list_repository.rs
│   │   ├── idempotency.rs
│   │   └── sweeper.rs         # expired idempotency keys
│   ├── queries/*.sql          # one file per query (data-model.md)
│   ├── migrations/*.sql       # embedded with sqlx::migrate!
│   ├── seeds/demo.sql         # dev profile only
│   ├── .sqlx/                 # committed offline query metadata
│   └── tests/                 # testcontainers: concurrency, idempotency, CAS, SC-007;
│                              # queries/*.sql for test-only SQL
├── api/                       # HTTP adapter + composition root (binary "tasklists")
│   ├── src/
│   │   ├── main.rs            # serve | healthcheck subcommands
│   │   ├── config.rs          # Config (research R12)
│   │   ├── app.rs             # router, middleware stack
│   │   ├── routes/{lists,tasks,health}.rs
│   │   ├── problem.rs  problem_types.rs
│   │   ├── rate_limit.rs      # sliding-window log (research R5)
│   │   ├── static_files.rs    # precompressed UI, SPA fallback, cache headers, CSP
│   │   └── telemetry.rs       # JSON logs, request ID, metrics
│   └── tests/                 # HTTP tests, OpenAPI ↔ domain limits test
└── testkit/                   # test support only (dev-dependency); not a layer
    ├── Cargo.toml             # publish = false; depends on domain, proptest
    └── src/lib.rs             # builders a_list(), a_task(), …; proptest strategies

ui/
├── package.json  package-lock.json  vite.config.ts  tsconfig.json
├── eslint.config.js  project.inlang/settings.json
├── messages/en.json           # message catalog (en-XA generated at build)
├── scripts/                   # generate-limits.ts, pseudo-locale.ts (run by `just generate`)
├── src/
│   ├── app.html
│   ├── routes/
│   │   ├── +layout.ts         # prerender shell, csr only
│   │   ├── +page.svelte       # home: create list, "Your lists"
│   │   └── lists/[listId]/+page.svelte
│   └── lib/
│       ├── api/client.ts      # openapi-fetch client (types generated)
│       ├── generated/         # api types, limits (not committed)
│       ├── components/        # CreateListForm, AddTaskForm, TaskItem, Notice, YourLists
│       ├── your-lists.ts      # localStorage rules (research R10)
│       ├── graphemes.ts       # Intl.Segmenter counter
│       └── submission.ts      # Idempotency-Key reuse rules (research R3)
├── tests/                     # Vitest component and unit tests; builders.ts
└── e2e/                       # Playwright: us1–us3, storage-failure, pseudo-locale, helpers

tests/
├── load/                      # k6: sc002.js, sc003.js, budgets.js
└── container/structure-test.yaml
```

**Structure Decision**: Cargo workspace with one crate per backend layer, so a forbidden
dependency fails the build (Principle IV); one `ui/` package built into the API image.
The feature's contract here is the design record; `openapi/openapi.yaml` becomes the single
living contract once implementation starts, and later features change that file.
To change it: edit `openapi/openapi.yaml`, copy it to `contracts/openapi.yaml`; `just lint` checks they match.

## Complexity Tracking

No violations. The UUIDv4 list IDs needed a deviation under constitution v3.3.0; v3.3.1 allows
UUIDv4 for IDs that act as access secrets, so no entry is needed.
