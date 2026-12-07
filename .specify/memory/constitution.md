# Tasklists Demo Constitution

## Core Principles

### I. Tracer-First Delivery (NON-NEGOTIABLE)

Source: "Tracer Bullets", *The Pragmatic Programmer* (20th Anniversary Ed., Topic 12).

- First feature MUST be a tracer: a thin slice through every layer, end to end
  (e.g. UI → logic → storage → back)
- Tracer code MUST be production quality and MUST be kept; grow it, never throw it away
- Prototypes are throwaway: label them as prototypes; do not merge them as tracer code
- Each feature's P1 user story MUST be its end-to-end tracer path: only the acceptance
  scenarios of one user journey through every layer, plus that journey's error handling;
  further scenarios MUST go to P2+ stories, which extend it
- The Foundational phase of a feature's tasks.md MUST hold only what the P1 user story needs;
  other infrastructure MUST go to the user story that first needs it
- New features MUST extend the existing skeleton; do not build a layer with no consumer
- If a layer must be built in isolation: justify it in the plan's Complexity Tracking
- Measure progress in working end-to-end use cases, not per-layer percentages

**Rationale**: End-to-end feedback exposes requirement and integration gaps early, while
they are cheap to fix. The system stays demonstrable; progress stays measurable. Feature
001's P1 story held 24 acceptance scenarios behind 40 Setup and Foundational tasks, so its
first end-to-end run came at task 89; a narrow P1 story and a Foundational phase scoped to it
keep that run early.

### II. Traceable Requirements

- Each Functional Requirement MUST be tested by at least one acceptance scenario
- Each Edge Case decision MUST be covered by a Functional Requirement
- Each fault, failure, or error on the P1 path MUST have a Functional Requirement,
  including invalid input, failed reads and writes, and conflicting requests

**Rationale**: Requirements without tests, and decisions without requirements, are how gaps
reach the plan. Covering the faults on the tracer path keeps its error handling explicit.

### III. Test-First (NON-NEGOTIABLE)

- Tests MUST be written and MUST fail before the code that makes them pass
  (Red → Green → Refactor)
- For a function under Principle XI: its Verus statement MUST be written first and MUST fail
  verification before the code that satisfies it
- Each layer MUST have its own test level:
  - Domain → unit tests and property-based tests (`proptest`)
  - Features → use-case tests against in-memory repository fakes
  - Repository → integration tests against a real PostgreSQL container (`testcontainers`)
  - API → contract tests generated from the OpenAPI document (Schemathesis)
  - UI → component tests (Vitest + Testing Library) and property-based tests (`fast-check`);
    a component that sends API requests MUST have model-based tests (`fc.commands`) over
    sequences of user actions and responses; code that can receive API responses out of order
    MUST be tested under `fc.scheduler`
  - P1 tracer path → end-to-end tests (Playwright) against the composed containers
- Each acceptance scenario in `spec.md` MUST map to at least one automated test; name the
  test after the scenario (e.g. `us1_add_task_to_empty_list`)
- Line coverage MUST be ≥ 90% for `domain` and `features`, ≥ 80% overall (`cargo-llvm-cov`)
- Mutation score for `domain` MUST be ≥ 80% (`cargo-mutants`)
- Tests MUST be deterministic: no sleeps, no wall-clock reads, no shared mutable state;
  inject clocks and ID generators
- Property-based test runs MUST use a fixed seed (e.g. `fc.configureGlobal`); if a run finds a
  counterexample: its shrunk input MUST be added as a regression example test
- If a bug is fixed: add a failing regression test first

**Rationale**: Tests written first pin behavior to requirements, not to implementation.
One test level per layer keeps failures local and fast to diagnose. In the UI, faults hide in
orders of actions and responses that example tests do not pick; model-based testing and
scheduled responses generate those orders and shrink a failure to its shortest form (fast-check
docs: "Model based testing", "Race conditions").

### IV. Layered Architecture

The system MUST have five layers with dependencies pointing inward only:

```text
UI ──HTTP──▶ API ──▶ Features ──▶ Domain ◀── Repository
```

- **Domain**: entities, value objects, aggregates, invariants, and repository ports (traits).
  MUST be pure: no I/O, no async runtime, no framework, no database crate
- **Features**: one module per use case (vertical slice, e.g. `create_list`, `add_task`,
  `complete_task`); each module holds its command or query, handler, and errors.
  MUST depend only on Domain
- **Repository**: adapters implementing Domain ports for PostgreSQL. MUST NOT contain
  business rules. MUST run each use case in one transaction
- **API**: HTTP adapter and composition root. Maps requests → feature commands and
  feature results → responses. MUST NOT contain business rules
- **UI**: renders state and collects input. MUST call only the public API. MUST NOT duplicate
  business rules beyond input hints (e.g. max length)
- Layer boundaries MUST be enforced at compile time: one Cargo crate per backend layer
  (`domain`, `features`, `repository`, `api`); a forbidden dependency MUST fail the build
- Illegal states MUST be unrepresentable: use newtypes and enums, validate in smart
  constructors, return `Result`; domain code MUST NOT panic (`unwrap`/`expect` denied by Clippy)

**Rationale**: Inward dependencies keep the domain testable and verifiable in isolation.
Vertical feature slices keep each use case readable in one place.

### V. Formally Verified Domain

- TLA+ models live in `formal/` at the repository root, each module with a TLC config of the
  same base name. A feature that changes domain state, state transitions, or concurrency rules
  MUST update the affected models during planning, and its plan names what changed
- There MUST be one model per domain, not per requirement (e.g. the test-container cleanup
  domain → `TestContainerCleanup`), and one integration model per workflow that crosses domains
- Each model MUST map each requirement it encodes to the operators that encode it
  (e.g. a header table: spec id → operator)
- After a behavioral spec change (e.g. a clarification), the affected models MUST be updated
  and TLC re-run before the next phase starts; an editorial-only change (wording, no behavior)
  needs no re-run
- TLC MUST pass on the affected models before planning starts, and again on the plan's model
  changes before implementation starts
- Each model MUST state its safety invariants explicitly
  (e.g. task belongs to exactly one list; task positions in a list are unique and contiguous;
  a stale version never overwrites a newer one)
- Each invariant MUST trace to at least one Functional Requirement and to at least one
  property-based test asserting the same invariant in Rust code: the domain, or the repository
  for invariants that depend on storage (e.g. locking, uniqueness, idempotency keys)
- Concurrent behavior MUST be modeled with at least two concurrent clients
  (e.g. two clients editing the same task → one succeeds, one gets a conflict)
- TLC MUST run in CI on bounded constants (e.g. ≤ 3 lists, ≤ 4 tasks, ≤ 2 clients),
  with deadlock checking on, and MUST report zero violations
- Model updates MUST be written during planning, before implementation tasks start
- If a feature changes no domain state, transitions, or concurrency rules: the plan records
  "No formal model change" with the reason

**Rationale**: Task ordering and concurrent edits are where simple apps hide subtle bugs.
Model checking finds them in the design; property tests hold the code to the same rules.

### VI. Contract-First API

- The API MUST be defined in an OpenAPI 3.1 document before implementation; it is the
  source of truth for server, typed UI client, and contract tests
- Paths MUST be versioned (e.g. `/api/v1/lists/{listId}/tasks`); breaking changes MUST
  use a new version
- Errors MUST use RFC 9457 Problem Details (`application/problem+json`) with stable `type` URIs
- Updates MUST use optimistic concurrency: `ETag` on reads, `If-Match` on writes;
  stale version → `412 Precondition Failed`; missing `If-Match` → `428 Precondition Required`
- `PUT` and `DELETE` MUST be idempotent; `POST` create MUST accept an `Idempotency-Key` header
- Collection endpoints MUST be paginated with opaque cursors; page size ≤ 100
- Input MUST be validated at the API boundary; unknown fields MUST be rejected
- The UI client MUST be generated from the OpenAPI document (`openapi-typescript`)

**Rationale**: A contract written first lets UI and API work in parallel and lets tests
fail before code exists. Explicit concurrency and error semantics cover the faults
required by Principle II.

### VII. Resource Efficiency

Budgets below are release gates; each MUST be measured in CI on every pull request.

| Metric | Budget |
|--------|--------|
| API container image (uncompressed) | ≤ 25 MB |
| API idle memory (RSS) | ≤ 30 MiB |
| API memory under load test | ≤ 64 MiB |
| API latency at 500 req/s mixed read/write, 1 vCPU | p95 ≤ 25 ms, p99 ≤ 100 ms |
| API start → ready | ≤ 1 s |
| UI initial JavaScript (gzip) | ≤ 50 KB |
| UI Lighthouse performance score | ≥ 95 |
| PostgreSQL container memory limit | ≤ 256 MiB |

- A regression > 10% against the `main` baseline MUST fail CI, even within budget
- A latency change of less than 1 ms against the `main` baseline is measurement noise and MUST
  NOT fail CI: at a p95 near 1 ms, 10% is within shared-runner variance (CI run 47629767789)
- Each query MUST be index-backed; N+1 queries are forbidden
- Caches MUST be bounded (size and TTL); unbounded buffers and queues are forbidden
- Release builds MUST use `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `strip = true`
- Blocking work MUST NOT run on async worker threads; use `spawn_blocking`
- If a dependency adds > 1 MB to the binary or > 5 KB gzip to the UI: justify it in the plan

**Rationale**: Measured budgets turn "fast and lean" into a testable property. Gating
regressions in CI keeps efficiency from eroding one pull request at a time.

### VIII. Container-Native Operations

- Every runtime component MUST run as an OCI container; local dev and CI MUST use the same
  `compose.yaml`
- Images MUST use multi-stage builds and a minimal base: API → `gcr.io/distroless/static`
  (static `musl` binary); PostgreSQL → official `alpine` image
- Base images MUST be pinned by digest
- Containers MUST run as non-root with a read-only root filesystem and all capabilities dropped
- Each service MUST declare CPU and memory limits in `compose.yaml`
- The API MUST expose `/health/live` and `/health/ready`; readiness MUST check the database
- The API MUST shut down gracefully on `SIGTERM` within 10 s, draining in-flight requests
- Configuration MUST come from environment variables; secrets MUST NOT be baked into images
- Logs MUST be structured JSON on stdout (`tracing`), carrying a request ID per request
- The API MUST expose Prometheus metrics at `/metrics` (request rate, errors, latency, RSS)
- Images MUST pass a Trivy scan with zero HIGH or CRITICAL findings

**Rationale**: Identical containers everywhere remove "works on my machine" gaps.
Minimal, locked-down images shrink attack surface, image size, and memory.

### IX. Single Source of Truth

Each value, name, query, and text MUST be defined in exactly one place:

- **SQL**: queries MUST live in `.sql` files under `repository/queries/`, loaded with
  `sqlx::query_file!` or `sqlx::query_file_as!`; migrations MUST live in
  `repository/migrations/`. Inline SQL strings are forbidden
- **SQL access**: only the `repository` crate MAY depend on `sqlx` (`cargo-deny` `bans` with
  `wrappers`); `just lint` MUST fail on SQL keywords (e.g. `SELECT`, `INSERT`) in Rust or
  TypeScript sources outside `repository/`
- **Schema names**: table and column names MUST appear only in migrations and query files
- **Business limits and rules** (e.g. title max 200 chars, page size max 100): MUST be named
  domain constants (e.g. `TaskTitle::MAX_LEN`). The OpenAPI schema MUST state the same value;
  a test MUST assert each OpenAPI limit equals its domain constant. The UI MUST read limits
  from a constants module generated from the OpenAPI document
- **Magic numbers**: literals other than `0`, `1`, `-1` MUST be named constants. TypeScript:
  `@typescript-eslint/no-magic-numbers`. Rust: enforced in review
- **Runtime config** (e.g. database URL, port, timeouts, pool size, log level): MUST be loaded
  once at startup into one typed, validated `Config` struct; defaults MUST live only in that
  struct. Missing or invalid config MUST exit non-zero with a message naming the variable.
  `.env.example` MUST list every variable. A test MUST cover the empty-environment case
- **UI text** (labels, messages, errors): MUST live in a message catalog
  (Paraglide JS, `messages/en.json`); literal user-facing strings in components are forbidden.
  An E2E run in a pseudo-locale MUST fail on any untranslated text
- **Error identifiers**: RFC 9457 `type` URIs MUST be defined in one constants module in `api`
  and documented in the OpenAPI document
- **Seed and demo data**: MUST live in `repository/seeds/`, MUST apply only in the dev profile,
  and MUST NOT ship in production images; migrations MUST NOT insert demo data
- **Test data**: MUST come from test-data builders, `proptest` generators, and `fast-check`
  arbitraries, not literals
  copied across tests
- **Secrets**: credentials, tokens, and keys MUST NOT appear in the repo; `gitleaks` MUST run in
  `just lint` and in the pre-commit hook with zero findings

**Rationale**: A value defined twice drifts. One source per value, enforced by tooling, makes
changes safe and keeps environments, layers, and languages in agreement.

### X. Build-Time Compilation

All compilation, code generation, and asset processing MUST happen during the image build,
never at container start or at request time:

- Image builds MUST use multi-stage Dockerfiles that produce, in build stages:
  - The Rust release binary (static `musl`)
  - The UI bundle, fully prerendered (SvelteKit `adapter-static`)
  - The OpenAPI TypeScript client and the generated UI constants module
  - The compiled Paraglide JS message catalog
  - Optimized UI images (`@sveltejs/enhanced-img` → AVIF/WebP with explicit dimensions)
- Migrations MUST be embedded in the binary at build time (`sqlx::migrate!`)
- SQLx MUST build offline: `.sqlx/` query metadata MUST be committed (`cargo sqlx prepare`);
  image builds MUST set `SQLX_OFFLINE=true`; CI MUST fail on stale metadata
  (`cargo sqlx prepare --check`)
- Runtime images built by this project MUST contain only release artifacts: no compiler,
  package manager, shell, source code, or build cache. `container-structure-test` MUST assert
  `cargo`, `rustc`, `node`, `npm`, `sh`, and source directories are absent
- The entrypoint MUST execute the prebuilt binary directly; install, build, or codegen steps
  at startup are forbidden
- Builds MUST be reproducible: `cargo build --locked`, `npm ci`, pinned toolchains; cache
  dependencies with `cargo-chef` and BuildKit cache mounts
- Build once, deploy many: one image per commit, tagged with the git SHA and promoted by
  digest; environments differ only by environment variables, never by rebuilds
- Generated code MUST NOT be committed, except `.sqlx/`; `just generate` produces it locally

**Rationale**: Work done at build time is done once and verified in CI. Nothing compiled at
startup means fast, predictable starts, smaller images, and no toolchain in production.

### XI. Proved Domain Code

- If a requirement's rule lives in domain code, in a pure decision function in `features`
  (no I/O, not `async`), or in a pure function in `api` (no I/O, not `async`) that the
  feature's plan names for proof: the function MUST carry a Verus `requires`/`ensures`
  statement of that rule, with a comment naming the requirement (e.g. `// FR-023`)
- Each statement MUST be shown to reject at least one planted bug (e.g. `<` changed to `<=`)
  before its task is done
- If a rule depends on something Verus cannot prove (e.g. PostgreSQL behavior, I/O,
  third-party crates such as `uuid`, `time`, `unicode-segmentation`, standard-library facts
  assumed with `assume_specification`): the plan's trusted list MUST name it, with the test
  that covers it
- Assumed standard-library facts MUST live in one crate (`verus-trusted`)
- Proof annotations MUST NOT change behavior and MUST vanish from builds that ship: Verus code
  compiles only behind the `verus` feature and the Verus cfg
- Verus MUST report zero errors in CI

**Rationale**: Tests sample inputs; a proof covers every input. A later change that breaks a
stated rule fails the build instead of reaching users.

## Technology Stack & Engineering Standards

**Stack** (major versions fixed here; exact versions pinned in the plan and lockfiles):

| Concern | Choice |
|---------|--------|
| Backend language | Rust stable, edition 2024 |
| HTTP server | Axum on Tokio |
| Database access | SQLx with compile-time checked queries |
| Database | PostgreSQL 18 |
| Migrations | `sqlx::migrate!`, embedded at build time, forward-only, applied at startup |
| UI | Svelte 5 + SvelteKit (`adapter-static`), TypeScript strict |
| UI text | Paraglide JS (message catalog compiled at build time) |
| UI images | `@sveltejs/enhanced-img` (optimized at build time) |
| UI hosting | Static bundle served by the API process at `/`; API at `/api/v1` (one origin, no CORS) |
| Formal methods | TLA+ with TLC (run in a container) |
| Code proofs | Verus, with the Rust toolchain its release requires |
| Tests | `cargo-nextest`, `proptest`, `testcontainers`, `cargo-mutants`, Vitest, `fast-check`, Playwright, Schemathesis |
| Load tests | k6 |
| Containers | Docker or Podman with Compose (BuildKit) |
| Image build cache | `cargo-chef`, BuildKit cache mounts |
| Image checks | Trivy, `container-structure-test` |
| Secret scanning | `gitleaks` |
| Task runner and hooks | `just`, `lefthook` |

**Standards**:

- Rust: `rustfmt`; Clippy with `-D warnings` and `clippy::pedantic`; `#![forbid(unsafe_code)]`
  in every crate except `testkit`; `cargo-deny` for licenses and advisories. Only the Verus
  check (gate 10) MAY cap lints to warnings, because Verus-generated code contains `unsafe`; no
  build that ships MAY cap lints
- `testkit` (test support only, never in a build that ships) MUST use `#![deny(unsafe_code)]`.
  Only its `containers` feature MAY hold `unsafe`, in one function that registers an exit
  handler with `libc::atexit`, because std has no safe API for it; that function MUST carry
  `#[allow(unsafe_code)]` and a `// SAFETY:` comment
- TypeScript: `strict: true`; ESLint + Prettier; `svelte-check` with zero errors
- SQL: parameterized queries only; no string-built SQL; `sqlfluff` (PostgreSQL dialect) on
  `repository/migrations/`, `repository/queries/`, and `repository/seeds/` with zero violations
- OpenAPI: Spectral (`spectral:oas` ruleset) with zero errors
- Containers: `hadolint` on every Dockerfile with zero warnings; `docker compose config` MUST pass
- Commits: `commitlint` enforces Conventional Commits
- Security: meet OWASP ASVS 5.0 Level 1; limit request body size; set security headers
  (CSP, `X-Content-Type-Options`, `Referrer-Policy`)
- Accessibility: meet WCAG 2.2 AA; Playwright E2E MUST run `axe-core` with zero violations
- Time: store UTC (`timestamptz`); render in the user's locale
- IDs: generated in the domain via an injected generator
  - Default → UUIDv7
  - If an ID acts as an access secret (e.g. a list address that MUST NOT be guessable):
    UUIDv4 from the OS random source. UUIDv7 embeds a millisecond timestamp, and common
    generators add a per-millisecond counter, so IDs created close together are predictable

**Tooling parity** (editor, pre-commit, and CI MUST report the same findings):

- Toolchains MUST be pinned: `rust-toolchain.toml` for Rust; `engines` and a lockfile for Node;
  the Verus release and the Rust toolchain it requires in the `justfile`
- Lint, format, and type-check config MUST live in the repo (e.g. `clippy.toml`,
  `rustfmt.toml`, `eslint.config.js`, `tsconfig.json`, `.sqlfluff`, `.spectral.yaml`,
  `.hadolint.yaml`, `.editorconfig`); editors MUST NOT rely on personal overrides
- One `just lint` command MUST run every check in CI gate 1; CI MUST call that command
- Pre-commit hooks (`lefthook`) MUST run format, lint, and `gitleaks` on staged files and
  `commitlint` on the commit message
- Language servers MUST read the repo config: `rust-analyzer` with Clippy as its check command;
  Svelte and TypeScript language servers with the repo `tsconfig.json` and ESLint config.
  Recommended editor setup lives in `AGENTS.md`

## Development Workflow & Quality Gates

- Follow the Spec Kit flow: constitution → specify → clarify → plan → tasks → analyze → implement
- Develop each feature on its numbered branch (e.g. `001-tasklists-tracer`); merge to `main`
  only through a pull request
- Commit messages MUST follow Conventional Commits (e.g. `feat(features): add complete_task`)
- The plan's Constitution Check MUST confirm, per feature:
  - P1 story is an end-to-end tracer through UI → API → Features → Domain → Repository
  - Every FR, edge case, and P1 fault traces to a test
  - Layer and crate dependencies follow Principle IV
  - TLA+ model in `formal/` updated and named in the plan, or "No formal model change" with a reason
  - Each rule under Principle XI is proved, or on the trusted list with its covering test
  - OpenAPI contract present and covers every new endpoint and error
  - Resource budgets unchanged, or a constitution amendment proposed
  - New SQL, limits, config, UI text, and error identifiers follow Principle IX
  - Every new artifact is produced at image build time (Principle X)
- CI MUST pass every gate before merge. The numbers name the gates, not a sequence: gates
  without a dependency MAY run in parallel jobs; gates 7–9 MUST run against the image that
  gate 6 built and checked, pulled by digest (Principle X: one image per commit, tagged with
  the git SHA). CI MAY skip a gate only through one path-filter list kept in one place; a
  change to CI configuration or the justfile MUST run every gate:
  1. Format and lint via `just lint` (Rust, TypeScript, Svelte, SQL, OpenAPI, Dockerfiles,
     Compose, commit messages), SQL-location check, `gitleaks`, `cargo sqlx prepare --check`
  2. Unit, property, and use-case tests
  3. Coverage and mutation thresholds
  4. TLC model checking
  5. Repository integration tests
  6. Container build, Trivy scan, image size check, `container-structure-test`
  7. Contract tests against the running container
  8. Playwright E2E + `axe-core` against `compose.yaml`, plus the pseudo-locale run
  9. k6 load test and resource budgets
  10. Code proofs via `just verify` (Verus) with zero errors
- A user story is done when its acceptance tests pass in CI against the composed containers

## Governance

- This constitution supersedes other project practices. Plans MUST pass the Constitution
  Check in `plan-template.md` before implementation.
- Amendments are made via `/speckit-constitution` and MUST update the version. The Sync
  Impact Report it drafts is removed before commit; the amendment's commit message MUST record
  the changes instead: old and new version, sections changed, and the reason for the bump.
- Versioning follows semantic versioning: MAJOR for principle removals or redefinitions,
  MINOR for new principles or sections, PATCH for clarifications.
- Reviews of specs, plans, and pull requests MUST verify compliance with the principles above.
- Replacing a stack choice or loosening a resource budget MUST be done by amendment;
  tightening a budget is a PATCH amendment.
- Deviations within a single feature MUST be justified in the plan's Complexity Tracking table.
- Runtime guidance for agents lives in `AGENTS.md`.

**Version**: 3.11.0 | **Ratified**: 2026-12-04 | **Last Amended**: 2026-12-07
