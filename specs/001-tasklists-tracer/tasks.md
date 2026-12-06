---

description: "Task list for feature 001-tasklists-tracer"
---

# Tasks: Tasklists Tracer

**Input**: Design documents from `/specs/001-tasklists-tracer/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/openapi.yaml](contracts/openapi.yaml),
[quickstart.md](quickstart.md), [formal/Tasklists.tla](../../formal/Tasklists.tla)

**Tests**: Required. Constitution Principle III (Test-First) is non-negotiable: write each test
task first, run it, and confirm it fails before starting the implementation tasks it covers.

**Organization**: Tasks are grouped by user story so each story can be built and tested on its
own. US1 is the end-to-end tracer (Principle I); US2 and US3 extend it.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: User story the task belongs to (US1, US2, US3)
- Field constraints are cited from [data-model.md](data-model.md) as `Entity.field`; the
  data model is the canonical definition

## Path Conventions

Paths follow [plan.md](plan.md#project-structure): Rust crates in `crates/`, the SvelteKit app
in `ui/`, load and container tests in `tests/`, the living API contract in `openapi/`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Workspace, tooling, containers, and CI skeleton

- [X] T001 Create the Cargo workspace in `Cargo.toml`: members `crates/domain`, `crates/features`, `crates/repository`, `crates/api`, `crates/testkit` (`testkit` is test support, not a layer: Principle IV); `[profile.release]` with `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `strip = true`; `[workspace.lints]` with `unsafe_code = "forbid"` and Clippy `pedantic`
- [X] T002 [P] Pin the toolchain in `rust-toolchain.toml`: current stable, components `rustfmt`, `clippy`, `llvm-tools-preview`, target `x86_64-unknown-linux-musl`
- [X] T003 [P] Create `crates/domain/Cargo.toml` and `crates/domain/src/lib.rs`: dependencies limited to `uuid` (features `v4`, `v7`), `unicode-segmentation`, `time`, `thiserror`; dev-dependency `testkit` (used only by `crates/domain/tests/`); Clippy `unwrap_used` and `expect_used` denied for this crate
- [X] T004 [P] Create `crates/features/Cargo.toml` and `crates/features/src/lib.rs`: depends on `domain` only; Cargo feature `testing` exposes the in-memory fake to other crates' tests; dev-dependency `testkit`
- [X] T005 [P] Create `crates/repository/Cargo.toml` and `crates/repository/src/lib.rs`: depends on `domain`, `sqlx` (features `postgres`, `runtime-tokio`, `uuid`, `time`, `json`, `macros`, `migrate`), `sha2`, `tokio`; dev-dependencies `testkit`, `testcontainers`, `proptest`, `tokio`
- [X] T006 [P] Create `crates/api/Cargo.toml` and `crates/api/src/main.rs` (binary name `tasklists`): depends on `domain`, `features`, `repository`, `axum`, `tokio`, `tower-http`, `serde`, `serde_json`, `tracing`, `tracing-subscriber`, `metrics`, `metrics-exporter-prometheus`; dev-dependencies `testkit`, `reqwest`, `serde_yaml`, `assert_cmd`, `testcontainers`
- [X] T007 [P] Configure `deny.toml`: license allow-list, advisories as errors, `[bans]` with `sqlx` wrappers `["repository"]` and `axum` wrappers `["api"]` (plan, Principle IX)
- [X] T008 [P] Add `clippy.toml`, `rustfmt.toml`, and `.editorconfig` at the repository root
- [X] T009 [P] Add linter configs at the repository root: `.sqlfluff` (dialect `postgres`), `.spectral.yaml` (`extends: ["spectral:oas"]`), `.hadolint.yaml`, `.gitleaks.toml`
- [X] T010 [P] Copy `specs/001-tasklists-tracer/contracts/openapi.yaml` to `openapi/openapi.yaml`; from here on, change only `openapi/openapi.yaml` (plan, Structure Decision)
- [X] T011 Scaffold the SvelteKit app in `ui/`: `ui/package.json` (`engines`, scripts `generate`, `build`, `check`, `lint`, `test`, `e2e`), `ui/svelte.config.js` (`adapter-static`, `fallback: 'index.html'`, `kit.csp` mode `hash`), `ui/vite.config.ts`, `ui/tsconfig.json` (`strict: true`), `ui/eslint.config.js` (`@typescript-eslint/no-magic-numbers`, ignoring `0`, `1`, `-1`), `ui/.prettierrc` (research R9)
- [X] T012 [P] Set up Paraglide JS in `ui/project.inlang/settings.json` (base locale `en`, locales `en`, `en-XA`); create `ui/messages/en.json`; write `ui/scripts/pseudo-locale.ts` that generates `ui/messages/en-XA.json` from `en.json` with bracketed, accented text (research R9)
- [X] T013 [P] Write `ui/scripts/generate-limits.ts`: read `openapi/openapi.yaml`, emit `ui/src/lib/generated/limits.ts` with `LIST_TITLE_MAX_GRAPHEMES` and `TASK_TITLE_MAX_GRAPHEMES` (from `x-max-graphemes`) and `MAX_TASKS` (from `maxItems`); run `openapi-typescript` to emit `ui/src/lib/generated/api.d.ts`; add `ui/src/lib/generated/` and `ui/messages/en-XA.json` to `.gitignore`
- [X] T014 Write the `justfile` with recipes `generate`, `build`, `up`, `down`, `down-clean`, `seed`, `lint` (CI gate 1, in order: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, `cargo sqlx prepare --workspace --check -- --all-targets`, `sqlfluff lint`, `spectral lint openapi/openapi.yaml`, `hadolint Dockerfile`, `docker compose config -q`, `npm run lint` (ESLint + Prettier check), `npm run check` (`svelte-check`), `scripts/check-sql-location.sh`, `scripts/check-layers.sh`, `gitleaks detect`, commitlint on the branch's commits), `test`, `test-repo`, `tlc`, `image-check`, `contract`, `e2e`, `e2e-pseudo`, `perf` as listed in [quickstart.md](quickstart.md#5-automated-validation)
- [X] T015 [P] Write `scripts/check-sql-location.sh` (fail on `SELECT`, `INSERT`, `UPDATE`, `DELETE` in `*.rs`, `*.ts`, `*.svelte` outside `crates/repository/queries/`, `crates/repository/migrations/`, `crates/repository/seeds/`, and `crates/repository/tests/queries/`, so SQL strings in repository `.rs` files are caught too) and `scripts/check-layers.sh` (fail if `cargo tree -p domain -e normal` includes `tokio`, `sqlx`, `axum`, or `proptest`; if `features` depends on `repository` or `api`; or if any crate has `testkit` as a normal (non-dev) dependency); call both from `just lint`
- [X] T016 [P] Configure `lefthook.yml` (pre-commit: format, lint, `gitleaks protect --staged`; commit-msg: commitlint) and `commitlint.config.mjs` (Conventional Commits; `@commitlint/cli` and `@commitlint/config-conventional` in `ui/package.json` devDependencies)
- [X] T017 Write the multi-stage `Dockerfile` and `.dockerignore` per research R13: stage `ui-build` (`npm ci`, `npm run generate`, `npm run build`, Brotli and gzip precompression), stages `rust-planner` and `rust-build` (`cargo-chef`, target `x86_64-unknown-linux-musl`, `SQLX_OFFLINE=true`, `--locked`), runtime `gcr.io/distroless/static:nonroot` pinned by digest with only `/app/tasklists` and `/app/ui`
- [X] T018 Write `compose.yaml` and `.env.example` per research R12 and R13. Every service runs non-root (`user`), with `read_only: true`, tmpfs `/tmp`, `cap_drop: [ALL]`, `cpus` and `mem_limit`, and an image pinned by digest (Principle VIII). Service `api`: `cpus: 1`, `mem_limit: 128m`, health check `["/app/tasklists", "healthcheck"]`. Service `db`: `postgres:18-alpine`, `user: "70:70"`, `cpus: 1`, `mem_limit: 256m`, tmpfs `/var/run/postgresql` (`uid=70,gid=70`), `shared_buffers=32MB`, `max_connections=20`, named volume at `/var/lib/postgresql` (PostgreSQL 18 image layout). Profile services, all non-root: `dev` one-shot seed loader (`user: "70:70"`, `cpus: 0.5`, `mem_limit: 64m`), `perf` k6 (`cpus: 1`, `mem_limit: 256m`), `contract` Schemathesis (`cpus: 1`, `mem_limit: 512m`), `tlc` TLC in `eclipse-temurin` JRE (`cpus: 2`, `mem_limit: 2g`, `-Xmx1500m`). Profiles `test` and `perf` set `RATE_LIMIT_CLIENT_IP_HEADER=X-Forwarded-For`
- [X] T019 [P] Write `tests/container/structure-test.yaml`: assert `cargo`, `rustc`, `node`, `npm`, `sh`, and `/src` are absent, `/app/tasklists` exists, and the image user is non-root (Principle X)
- [X] T020 [P] Write the CI workflow `.github/workflows/ci.yml` running the 9 constitution gates in order through `just` recipes

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Contract fix, domain basics, config, problem responses, health, static UI serving,
database connection, UI shell, and test harnesses

**⚠️ CRITICAL**: No user story work starts until this phase is complete

### Tests for the foundation (write first, confirm they fail)

- [X] T021 Add a `413` response with problem type `payload-too-large` to every write operation in `openapi/openapi.yaml` (gap found during task generation: the 16 KiB body limit in research R12 had no documented response); re-run Spectral with zero errors
- [X] T022 [P] Write failing tests for `Config` in `crates/api/tests/config.rs`: empty environment → error naming `DATABASE_URL`; each invalid value (e.g. `RATE_LIMIT_MAX_CHANGES=0`, `LISTEN_ADDR=x`) → error naming the variable; defaults equal research R12; the binary exits with code `2` on a config error (`assert_cmd`)
- [X] T023 [P] Write failing tests for problem responses in `crates/api/tests/problems.rs`: every type in `problem_types` serializes as `application/problem+json` with `type`, `title`, `status`; a body of `REQUEST_BODY_LIMIT_BYTES` + 1 bytes (from `Config` defaults, no literal) → `413` `payload-too-large`; a body of exactly `REQUEST_BODY_LIMIT_BYTES` is not rejected for size; malformed JSON → `400` `malformed-request`
- [X] T024 [P] Write failing tests for health in `crates/api/tests/health.rs`: `/health/live` → `200`; `/health/ready` → `200` with the database up and `503` with it stopped (`testcontainers`)
- [X] T025 [P] Write failing tests for static UI serving in `crates/api/tests/static_files.rs`: Brotli or gzip file chosen by `Accept-Encoding`; unknown non-API path → `index.html`; `/_app/immutable/*` → `Cache-Control: public, max-age=31536000, immutable`; `index.html` → `no-cache`; CSP, `X-Content-Type-Options`, and `Referrer-Policy` on every response; unknown `/api/*` path → `404` problem JSON
- [X] T026 [P] Write a failing shutdown test in `crates/api/tests/shutdown.rs`: on `SIGTERM`, an in-flight request completes and the process exits within `SHUTDOWN_GRACE_SECONDS`
- [X] T027 [P] Write the repository test helper `crates/repository/tests/common/mod.rs`: start PostgreSQL 18 with `testcontainers`, run migrations, return a pool; `shared_pool()` returns a pool on one container per test binary (other tests use their own lists and keys, so no shared rows); `isolated_db()` starts a new container for one test and offers stop and restart, used only by storage-failure tests
- [X] T028 [P] Write the Playwright setup: `ui/playwright.config.ts` (base URL `http://localhost:8080`, `compose.yaml` with profile `test`, a unique `X-Forwarded-For` per test via `extraHTTPHeaders` so each test has its own rate-limit bucket; two projects: `main` (all specs except `storage-failure.spec.ts`, fully parallel) and `storage-failure` (only `storage-failure.spec.ts`, `dependencies: ['main']`, serial mode), so no test runs while the database is stopped), `ui/e2e/helpers/db.ts` (`stopDatabase`, `startDatabase` via `docker compose stop|start db`; `startDatabase` waits for `/health/ready` → `200` with `expect.poll`, no fixed sleeps), `ui/e2e/helpers/a11y.ts` (axe-core check expecting zero violations)
- [X] T029 [P] Write the Vitest setup in `ui/vitest.config.ts` and `ui/tests/setup.ts` (jsdom, Testing Library)

### Implementation for the foundation

- [X] T030 [P] Implement IDs in `crates/domain/src/ids.rs`: `ListId` (UUIDv4, [data-model.md](data-model.md) `TaskList.id`), `TaskId` (UUIDv7, `Task.id`), and `IdempotencyKey::parse` (data-model.md `IdempotencyKey`)
- [X] T031 [P] Implement `Timestamp` (UTC) in `crates/domain/src/time.rs`, the `Clock`, `ListIdGenerator`, and `TaskIdGenerator` ports in `crates/domain/src/ports.rs`, and shared errors in `crates/domain/src/errors.rs` (data-model.md, Ports)
- [X] T032 Implement `Config` in `crates/api/src/config.rs` per research R12 (makes the `config.rs` tests pass)
- [X] T033 [P] Implement `crates/api/src/problem.rs` and `crates/api/src/problem_types.rs`: every problem type from research R7 plus `payload-too-large`, under `https://tasklists.example/problems/` (single source, Principle IX)
- [X] T034 [P] Implement `crates/api/src/telemetry.rs`: JSON `tracing` logs on stdout with a request ID per request (`x-request-id`, generated if absent); Prometheus `/metrics` with request rate, errors, latency, and RSS
- [X] T035 Implement database setup in `crates/repository/src/lib.rs`: `connect` builds the pool (`DB_POOL_MAX`, `DB_ACQUIRE_TIMEOUT_MS`, per-connection `statement_timeout` from `DB_STATEMENT_TIMEOUT_MS`), `migrate` runs `sqlx::migrate!("./migrations")`, `ping` checks readiness; connection, timeout, and I/O errors map to `StorageUnavailable` (research R8)
- [X] T036 Implement `crates/api/src/static_files.rs` per research R9 (makes the `static_files.rs` tests pass)
- [X] T037 Implement `crates/api/src/routes/health.rs`, the `healthcheck` subcommand in `crates/api/src/main.rs`, and the router in `crates/api/src/app.rs` with middleware order request ID → trace → timeout → body limit (`413`) → security headers → routes (makes the `health.rs` and `problems.rs` tests pass)
- [X] T038 Implement startup and shutdown in `crates/api/src/main.rs`: load `Config` (exit `2` on error), connect, migrate, serve on `LISTEN_ADDR`, drain on `SIGTERM` within `SHUTDOWN_GRACE_SECONDS` (makes the `shutdown.rs` test pass)
- [X] T039 [P] Implement the UI shell: `ui/src/app.html`, `ui/src/routes/+layout.ts` (`prerender = true`, `ssr = false`), `ui/src/routes/+layout.svelte` (locale from `?lang=`), `ui/src/lib/api/client.ts` (`openapi-fetch` client that turns problem JSON into a typed result), `ui/src/lib/components/Notice.svelte` (`aria-live="polite"`)
- [X] T040 Run `just tlc` on `formal/Tasklists.tla` and confirm zero violations before story work starts (Principle V)

**Checkpoint**: `just build && just up` → `/health/ready` returns `200`; `/` serves the UI shell;
`just lint` passes

---

## Phase 3: User Story 1 - Create a list, add a task, see it after reload (Priority: P1) 🎯 MVP

**Goal**: The end-to-end tracer: entry → validation → save → display → reload, with every P1
failure handled (FR-001 to FR-016, FR-021 to FR-024)

**Independent Test**: Create a list, add a task, reload, and see both; then run each failure
scenario (US1 scenarios 1–23) and see its message with the entered text kept

### Tests for User Story 1 (write first, confirm they fail) ⚠️

- [X] T041 [US1] Write test-data builders and generators (Principle IX: no literal test data): `crates/testkit/Cargo.toml` (`publish = false`; depends on `domain`, `proptest`) and `crates/testkit/src/lib.rs` (`#![allow(clippy::expect_used)]`: a failed builder fails only a test; builders `a_list()`, `a_task()`, `a_list_title()`, `a_task_title()` with `.with_*` overrides; `proptest` strategies `valid_list_title()`, `valid_task_title()`, `too_long_title(max)`, `blank_title()`, `grapheme_edge_cases()` (combining marks, ZWJ emoji, whitespace); lengths derived from `MAX_GRAPHEMES` and `MAX_TASKS`, never literals); `ui/tests/builders.ts` and `ui/e2e/helpers/builders.ts` (titles from `ui/src/lib/generated/limits.ts`, unique per test). Test versions of the domain ports: `FixedClock` (starts at a given `Timestamp`; `set(t)`, `advance(duration)`; no system-time reads) and `SequentialIds` (implements `ListIdGenerator` and `TaskIdGenerator`; repeatable from a seed: UUIDv4 via `uuid::Builder::from_random_bytes` on seeded bytes, UUIDv7 via `uuid::Builder::from_unix_timestamp_millis` using the `FixedClock` time and a counter), so a test run always produces the same IDs (Principle III). Use `testkit` only from `tests/` directories (integration tests), not from `#[cfg(test)]` modules in `src/`, so types match across the dev-dependency cycle. Every later test task uses them
- [X] T042 [P] [US1] Write property tests for title rules (invariant I9) in `crates/domain/tests/title_properties.rs` covering data-model.md `ListTitle` (`TaskList.title`) and `TaskTitle` (`Task.title`): arbitrary Unicode including whitespace and ZWJ emoji sequences; boundaries at `MAX_GRAPHEMES` and `MAX_GRAPHEMES + 1` from `valid_*_title()` and `too_long_title(MAX_GRAPHEMES)`; each value from `grapheme_edge_cases()` counts as 1
- [X] T043 [P] [US1] Write property tests for `TaskList::add_task` (invariants I1–I3) in `crates/domain/tests/task_list_properties.rs` covering data-model.md `TaskList.tasks`, `Task.position`, `Task.status`, and `Task.version`: 0–150 adds → length ≤ 100, positions exactly 1..n, extra adds → `ListFull`, every new task `Open` with version 1
- [X] T044 [P] [US1] Write use-case tests in `crates/features/tests/create_list.rs`: created, title errors (`Required`, `TooLong`), replayed key, key reused with another body, storage unavailable
- [X] T045 [P] [US1] Write use-case tests in `crates/features/tests/add_task.rs`: added at the end, title errors, list not found, list full at 100, replayed key, storage unavailable
- [X] T046 [P] [US1] Write use-case tests in `crates/features/tests/get_list.rs`: found with tasks in position order, not found, storage unavailable
- [X] T047 [P] [US1] Write repository tests in `crates/repository/tests/lists_and_tasks.rs`: create and read a list; tasks read in position order; repeated titles stored as separate rows (FR-008); `proptest` over random sequences of create-list and add-task calls with random list IDs (existing and unknown): every task row belongs to an existing list; unknown list → `NotFound` and no row (invariant I4); row checks use `tests/queries/count_tasks_by_list.sql` and `tests/queries/count_orphan_tasks.sql`
- [X] T048 [P] [US1] Write concurrency tests in `crates/repository/tests/concurrency.rs`: 2–20 concurrent adds to one list → each stored once, positions 1..n (US1-18; invariants I1, I3); concurrent adds to a list with 99 tasks → exactly one succeeds, others `ListFull` (US1-22; invariants I2, I6); `proptest` over random concurrent batches near the limit
- [X] T049 [P] [US1] Write idempotency tests in `crates/repository/tests/idempotency.rs`: same key and body → stored response, one row; `proptest` over random batches of keys, each delivered 1–5 times concurrently, mixing same and changed bodies: one row per key, replays return the stored response, changed bodies → `KeyReused` (invariant I5); same key with another body → `KeyReused`; a rejected or failed request leaves no key row; the sweeper, driven by `FixedClock`: keys created before `now − IDEMPOTENCY_TTL_HOURS` are deleted in batches of at most `IDEMPOTENCY_SWEEP_BATCH_SIZE`, and keys at or after the cutoff are kept; advance the clock instead of waiting (no sleeps, no wall-clock reads); row checks use `tests/queries/count_idempotency_keys.sql` and `tests/queries/count_task_lists.sql`
- [X] T050 [P] [US1] Write storage-failure tests in `crates/repository/tests/storage_failure.rs`: database stopped → `StorageUnavailable` within `DB_ACQUIRE_TIMEOUT_MS`; after restart, nothing from the failed request is stored (checked with `tests/queries/count_*.sql`); each test uses `isolated_db()`
- [X] T051 [P] [US1] Write the address-guessing test (SC-007) in `crates/repository/tests/address_guessing.rs`: store 10,000 lists, query 1,000,000 random UUIDv4 values in batches of 10,000 with `tests/queries/select_lists_by_ids.sql` (`= ANY($1)`), expect 0 hits
- [X] T052 [P] [US1] Write the limits test (Principle IX) in `crates/api/tests/limits_match_openapi.rs`: `x-max-graphemes` of `ListTitle` and `TaskTitle` and `maxItems` of `TaskList.tasks` in `openapi/openapi.yaml` equal `ListTitle::MAX_GRAPHEMES`, `TaskTitle::MAX_GRAPHEMES`, and `TaskList::MAX_TASKS`
- [X] T053 [P] [US1] Write HTTP tests for lists in `crates/api/tests/lists_http.rs`: `POST /api/v1/lists` → `201` with `Location` and empty `tasks`; trimmed title stored; `422` `validation-failed` with codes `required` and `too-long` (`limit: 100`); `400` for missing `Idempotency-Key`, unknown field, and bad JSON; replay returns the same body; `GET /api/v1/lists/{listId}` → `200` with strong `ETag`; unknown or malformed ID → `404` or `400`; database stopped → `503` `storage-unavailable` with `Retry-After`
- [X] T054 [P] [US1] Write HTTP tests for adding tasks in `crates/api/tests/tasks_http.rs`: `POST /api/v1/lists/{listId}/tasks` → `201` with `Location`, status `open`, version 1, next position; `422` codes with `limit: 200`; `404` `list-not-found`; `409` `list-full` at 100 tasks; replay returns the same body
- [X] T055 [P] [US1] Write rate-limit tests in `crates/api/tests/rate_limit.rs`: assert the `Config` defaults `RATE_LIMIT_MAX_CHANGES` and `RATE_LIMIT_WINDOW_SECONDS` equal FR-024 (30 changes, 60 s); then, using those `Config` values and an injected clock (no literals): writes up to the limit accepted, the next rejected; the window slides; 100 writes within one window → exactly the limit accepted (SC-008); `retryAfterSeconds` = oldest accepted + window − now, rounded up; after advancing the clock by `retryAfterSeconds`, the next write is accepted (second half of US1 scenario 23); key table capped at `RATE_LIMIT_MAX_CLIENTS` with sweep and least-recently-active eviction; over HTTP (app built with the injected clock and a `testcontainers` database): 100 add-task writes from one address within one window → exactly `RATE_LIMIT_MAX_CHANGES` tasks stored, counted through `GET /api/v1/lists/{listId}` (`tasks.length`), not SQL, and the rest `429` `rate-limited` with `Retry-After` (SC-008); `GET` never limited; client address read from `RATE_LIMIT_CLIENT_IP_HEADER` only when set
- [X] T056 [P] [US1] Write UI unit tests in `ui/tests/graphemes.test.ts` (counts with `Intl.Segmenter`, matches the server examples) and `ui/tests/submission.test.ts` (new `Idempotency-Key` for new text; same key when resubmitting unchanged text after a failure or lost response; new key after success)
- [X] T057 [P] [US1] Write component tests in `ui/tests/CreateListForm.test.ts` and `ui/tests/AddTaskForm.test.ts`: live counter against generated limits; on `422`, `409`, `429`, or `503` the entered text stays and the matching message shows, linked with `aria-describedby`; on success the task field clears
- [X] T058 [P] [US1] Write component tests for the list page in `ui/tests/ListPage.test.ts`: empty-list message; tasks in order; list-not-found message with a link home; loading-failed message with a retry button and no empty-list message
- [X] T059 [P] [US1] Write E2E tests in `ui/e2e/us1.spec.ts`: one test per US1 acceptance scenario 1–23, named `us1_<NN>_<slug>` (e.g. `us1_06_task_shown_after_reload`); scenarios 13–15 go in `ui/e2e/storage-failure.spec.ts` (keeping their `us1_<NN>_<slug>` names) and use `stopDatabase`/`startDatabase`; scenarios 18 and 22 use two browser contexts; scenario 23 asserts the rejection, the kept text, and the wait shown in seconds, and does not wait: its "wait, then succeed" half is covered by T055 with the injected clock (no sleeps, Principle III); every test runs the axe-core check
- [X] T060 [P] [US1] Write the Schemathesis config in `tests/contract/schemathesis.toml` for `createList`, `getList`, and `addTask` (generated `Idempotency-Key` per request; run with profile `contract` and a raised `RATE_LIMIT_MAX_CHANGES` so fuzzing is not throttled)

### Implementation for User Story 1

- [X] T061 [P] [US1] Implement `ListTitle` and `TaskTitle` in `crates/domain/src/title.rs` per data-model.md `ListTitle`, `TaskTitle`, `TaskList.title`, and `Task.title`, with constants `MAX_GRAPHEMES` (makes `title_properties.rs` pass)
- [X] T062 [P] [US1] Implement `Task`, `TaskStatus`, and `Version` in `crates/domain/src/task.rs` per data-model.md `Task.id`, `Task.list_id`, `Task.title`, `Task.position`, `Task.status`, `Task.version`, `Task.created_at`, and `Task.updated_at` (creation only; status changes come in US2)
- [X] T063 [US1] Implement `TaskList` in `crates/domain/src/task_list.rs` per data-model.md `TaskList.id`, `TaskList.title`, `TaskList.created_at`, and `TaskList.tasks`: `create`, `add_task`, `can_add`, constant `MAX_TASKS` (makes `task_list_properties.rs` pass)
- [X] T064 [US1] Add the `TaskListRepository` port to `crates/domain/src/ports.rs` with `create_list`, `get_list`, `add_task` (each write takes an `IdempotencyKey` and a request fingerprint) and outcomes `Created`, `Replayed`, `NotFound`, `ListFull`, `KeyReused`, plus `Err(StorageUnavailable)` (data-model.md, Ports)
- [X] T065 [P] [US1] Write migration `crates/repository/migrations/0001_create_task_lists.sql` per data-model.md `task_lists.id`, `task_lists.title`, `task_lists.task_count`, and `task_lists.created_at`
- [X] T066 [P] [US1] Write migration `crates/repository/migrations/0002_create_tasks.sql` per data-model.md `tasks.id`, `tasks.list_id`, `tasks.position`, `tasks.title`, `tasks.status`, `tasks.version`, `tasks.created_at`, and `tasks.updated_at`, with `UNIQUE (list_id, position)`
- [X] T067 [P] [US1] Write migration `crates/repository/migrations/0003_create_idempotency_keys.sql` per data-model.md `idempotency_keys.key`, `idempotency_keys.fingerprint`, `idempotency_keys.response_status`, `idempotency_keys.response_body`, and `idempotency_keys.created_at`, with an index on `created_at`
- [X] T068 [P] [US1] Write the US1 query files in `crates/repository/queries/`: `insert_idempotency_key.sql`, `select_idempotency_key.sql`, `complete_idempotency_key.sql`, `insert_list.sql`, `select_list.sql`, `select_tasks_by_list.sql`, `lock_list_for_add.sql`, `insert_task.sql`, `increment_task_count.sql`, `delete_expired_idempotency_keys.sql` (data-model.md, Queries)
- [X] T069 [US1] Implement key handling in `crates/repository/src/idempotency.rs` per research R3: claim with `ON CONFLICT DO NOTHING` as the first statement, replay on the same fingerprint (SHA-256 of method, path, body), `KeyReused` otherwise, store only successful responses (data-model.md `idempotency_keys.fingerprint`, `idempotency_keys.response_body`)
- [X] T070 [US1] Implement `create_list`, `get_list`, and `add_task` in `crates/repository/src/pg_task_list_repository.rs`: one transaction per use case; `add_task` locks the list row, checks `TaskList::can_add`, inserts at `task_count + 1`, increments `task_count` (research R2) (makes the US1 repository tests pass)
- [X] T071 [US1] Implement the expiry sweeper in `crates/repository/src/sweeper.rs`: every `IDEMPOTENCY_SWEEP_INTERVAL_SECONDS` delete keys with `created_at` before `clock.now() − IDEMPOTENCY_TTL_HOURS`, the cutoff computed in Rust from the injected `Clock` and passed to `delete_expired_idempotency_keys.sql` as a parameter (no `now()` in SQL), in batches of at most `IDEMPOTENCY_SWEEP_BATCH_SIZE` (research R3; data-model.md `idempotency_keys.created_at`)
- [X] T072 [P] [US1] Write dev seed data in `crates/repository/seeds/demo.sql` (two lists with a few tasks; loaded only by the `dev` profile)
- [X] T073 [US1] Generate offline query metadata with `cargo sqlx prepare --workspace -- --all-targets` into `crates/repository/.sqlx/` and commit it
- [X] T074 [US1] Implement the in-memory repository fake in `crates/features/src/testing.rs` with the same outcomes as the PostgreSQL adapter
- [X] T075 [P] [US1] Implement the use case in `crates/features/src/create_list.rs` (makes `create_list.rs` tests pass)
- [X] T076 [P] [US1] Implement the use case in `crates/features/src/get_list.rs` (makes `get_list.rs` tests pass)
- [X] T077 [P] [US1] Implement the use case in `crates/features/src/add_task.rs` (makes `add_task.rs` tests pass)
- [X] T078 [P] [US1] Implement the sliding-window limiter in `crates/api/src/rate_limit.rs` per research R5; takes the injected `Clock` (no `Instant::now()` or system-time reads), so T055 drives it with `testkit::FixedClock` (makes the `rate_limit.rs` unit tests pass)
- [X] T079 [P] [US1] Implement request extractors in `crates/api/src/extract.rs`: `Idempotency-Key` (missing → `idempotency-key-missing`), JSON bodies with unknown fields rejected (`malformed-request`), request fingerprint
- [X] T080 [US1] Implement `crates/api/src/routes/lists.rs`: `POST /api/v1/lists` (`201`, `Location`) and `GET /api/v1/lists/{listId}` (`200`, strong `ETag`), mapping outcomes to the problem types in `problem_types.rs`
- [X] T081 [US1] Implement `POST /api/v1/lists/{listId}/tasks` in `crates/api/src/routes/tasks.rs` (`201`, `Location`; `404`, `409`, `422` mappings)
- [X] T082 [US1] Wire US1 into `crates/api/src/app.rs` and `crates/api/src/main.rs`: routes, rate limiter on `POST` and `PUT`, sweeper task, OS-random `ListIdGenerator` (UUIDv4, research R1), UUIDv7 `TaskIdGenerator`, system `Clock` (makes `lists_http.rs`, `tasks_http.rs`, and `rate_limit.rs` HTTP tests pass)
- [X] T083 [P] [US1] Add US1 messages to `ui/messages/en.json`: form labels, counters, empty-list, list-not-found, title-required, title-too-long, list-full, too-many-requests (with seconds), saving-failed, loading-failed, try-again
- [X] T084 [P] [US1] Implement `ui/src/lib/graphemes.ts` and `ui/src/lib/submission.ts` (makes `graphemes.test.ts` and `submission.test.ts` pass)
- [X] T085 [P] [US1] Implement `ui/src/lib/components/CreateListForm.svelte` (limit from `ui/src/lib/generated/limits.ts`; on `201` navigate to `/lists/{id}`)
- [X] T086 [P] [US1] Implement `ui/src/lib/components/AddTaskForm.svelte` and a display-only `ui/src/lib/components/TaskItem.svelte` (title and status)
- [X] T087 [US1] Implement the home page `ui/src/routes/+page.svelte` with `CreateListForm`
- [X] T088 [US1] Implement the list page `ui/src/routes/lists/[listId]/+page.svelte`: load via `getList`; title, ordered tasks, empty-list message, list-not-found, loading-failed with retry; `AddTaskForm` appends the returned task (makes `ListPage.test.ts` pass)
- [X] T089 [US1] Run `just e2e` for `ui/e2e/us1.spec.ts` and the US1 tests in `ui/e2e/storage-failure.spec.ts`, and `just contract` for the US1 operations; fix until all 23 scenarios pass, then run [quickstart.md](quickstart.md) sections 1–3

**Checkpoint**: US1 works end to end in containers; this is the MVP and the tracer

---

## Phase 4: User Story 2 - Mark a task as done or open (Priority: P2)

**Goal**: Status changes with conflict detection (FR-017 to FR-021)

**Independent Test**: On a list from US1, mark a task done, reload, mark it open, reload; then
change one task from two browsers and see the "changed by another user" notice (US2 scenarios
1–6)

### Tests for User Story 2 (write first, confirm they fail) ⚠️

- [X] T090 [P] [US2] Write property tests for status changes (invariants I7, I8) in `crates/domain/tests/task_status_properties.rs` covering data-model.md `Task.status` and `Task.version`: random sequences of fresh and stale changes; at most one accepted change per version; `version = 1 + accepted changes`; same-status change accepted and versioned
- [X] T091 [P] [US2] Write use-case tests in `crates/features/tests/set_task_status.rs`: changed, stale version → `Stale` with the current task, list or task not found, replayed key, storage unavailable
- [X] T092 [P] [US2] Write repository tests in `crates/repository/tests/status_cas.rs`: compare-and-set success; two concurrent changes from one version → exactly one succeeds and the other gets `Stale` with the current task, repeated 100 times on fresh tasks (US2-4, SC-004); change and change back, then a change from the first version → rejected (US2-5); replayed key after a lost response → stored `200`; a `412` leaves no key row (checked with `tests/queries/count_idempotency_keys.sql`); `proptest` over random interleavings (invariant I7)
- [X] T093 [P] [US2] Write HTTP tests in `crates/api/tests/status_http.rs`: `PUT /api/v1/lists/{listId}/tasks/{taskId}/status` → `200` with version + 1; stale `If-Match` → `412` `task-changed` with `currentTask`; missing `If-Match` → `428`; malformed `If-Match` → `400`; unknown task → `404` `task-not-found`; database stopped → `503`; the request counts toward the rate limit
- [X] T094 [P] [US2] Write component tests in `ui/tests/TaskItem.test.ts`: checkbox toggles status; `412` → shows `currentTask` status and the "changed by another user" notice; `503` → previous status stays and saving-failed shows with try-again
- [X] T095 [P] [US2] Write E2E tests in `ui/e2e/us2.spec.ts`: one test per US2 scenario 1–6, named `us2_<NN>_<slug>`; scenarios 4 and 5 use two browser contexts; scenario 6 goes in `ui/e2e/storage-failure.spec.ts` (name `us2_06_<slug>`) and uses `stopDatabase`/`startDatabase`; every test runs the axe-core check
- [X] T096 [P] [US2] Extend `tests/contract/schemathesis.toml` to cover `setTaskStatus`

### Implementation for User Story 2

- [X] T097 [US2] Implement `Task::change_status` in `crates/domain/src/task.rs` per data-model.md `Task.status`, `Task.version`, `Task.updated_at`, and the `Version` value object (makes `task_status_properties.rs` pass)
- [X] T098 [US2] Add `set_task_status` and the `Stale(Task)` outcome to the `TaskListRepository` port in `crates/domain/src/ports.rs`, and support them in `crates/features/src/testing.rs`
- [X] T099 [P] [US2] Write query files `crates/repository/queries/update_task_status.sql` (compare-and-set on data-model.md `tasks.version`, setting `tasks.status` and `tasks.updated_at`) and `crates/repository/queries/select_task.sql`
- [X] T100 [US2] Implement `set_task_status` in `crates/repository/src/pg_task_list_repository.rs` per research R4, with key handling from `idempotency.rs`; refresh `crates/repository/.sqlx/` (makes `status_cas.rs` pass)
- [X] T101 [US2] Implement the use case in `crates/features/src/set_task_status.rs` (makes `set_task_status.rs` tests pass)
- [X] T102 [US2] Implement `PUT /api/v1/lists/{listId}/tasks/{taskId}/status` in `crates/api/src/routes/tasks.rs`: parse `If-Match: "<n>"` into `Version`; map outcomes to `200`, `412` with `currentTask`, `428`, `404` `task-not-found` (makes `status_http.rs` pass)
- [X] T103 [P] [US2] Add US2 messages to `ui/messages/en.json`: mark done, mark open, changed-by-another-user
- [X] T104 [US2] Make `ui/src/lib/components/TaskItem.svelte` interactive: labeled checkbox, `If-Match` from the task's `version`, `Idempotency-Key` via `submission.ts`, notice and revert handling (makes `TaskItem.test.ts` pass)
- [X] T105 [US2] Run `just e2e` for `ui/e2e/us2.spec.ts` and the US2 test in `ui/e2e/storage-failure.spec.ts`, and `just contract` for `setTaskStatus`; fix until all 6 scenarios pass and `ui/e2e/us1.spec.ts` still passes

**Checkpoint**: US1 and US2 both pass their E2E suites

---

## Phase 5: User Story 3 - Return to your lists from the home page (Priority: P3)

**Goal**: "Your lists" kept only in the browser (FR-025 to FR-029)

**Independent Test**: Create a list and open another from its link in one browser, close the tab,
open the home page, and see both lists newest first; a second browser shows neither (US3
scenarios 1–6)

### Tests for User Story 3 (write first, confirm they fail) ⚠️

- [X] T106 [P] [US3] Write unit tests in `ui/tests/your-lists.test.ts` covering the data-model.md browser storage entry fields `id`, `title`, and `lastUsedAt` under key `tasklists.yourLists.v1`: insert or move to front; at most 50 entries, least recently used dropped; storage that throws, unparsable JSON, or invalid entries → unavailable, nothing written; no network calls
- [X] T107 [P] [US3] Write component tests in `ui/tests/YourLists.test.ts`: hidden with no entries or no storage; entries newest first; each links to `/lists/{id}`
- [X] T108 [P] [US3] Write E2E tests in `ui/e2e/us3.spec.ts`: one test per US3 scenario 1–6, named `us3_<NN>_<slug>`; scenario 4 uses a second browser context; scenario 6 uses `page.addInitScript` to make `localStorage` throw; every test runs the axe-core check

### Implementation for User Story 3

- [X] T109 [US3] Implement `ui/src/lib/your-lists.ts` per research R10 and the data-model.md browser storage entry fields `id`, `title`, and `lastUsedAt` (makes `your-lists.test.ts` pass)
- [X] T110 [P] [US3] Implement `ui/src/lib/components/YourLists.svelte` (makes `YourLists.test.ts` pass) and add its messages to `ui/messages/en.json`
- [X] T111 [US3] Record lists in `ui/src/lib/components/CreateListForm.svelte` (after `201`) and `ui/src/routes/lists/[listId]/+page.svelte` (after `200`); show `YourLists` in `ui/src/routes/+page.svelte`
- [X] T112 [US3] Run `just e2e` for `ui/e2e/us3.spec.ts`; fix until all 6 scenarios pass and the US1 and US2 suites still pass

**Checkpoint**: All three stories pass their E2E suites

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Budgets, quality gates, and validation across all stories

- [X] T113 [P] Write the pseudo-locale E2E test in `ui/e2e/pseudo-locale.spec.ts`: open each page and state with `?lang=en-XA`; reach error states (`404`, `409`, `412`, `429`, `503`) with `page.route` returning the matching problem JSON, never by stopping the database; fail on any visible text without pseudo-locale markers
- [X] T114 [P] Write the k6 script `tests/load/sc002.js` (SC-002: 50 virtual users on distinct `X-Forwarded-For` values, one add every 2 s each; 95% of adds ≤ 1 s)
- [X] T115 [P] Write the k6 script `tests/load/sc003.js` (SC-003: 50 adds to one empty list within one second, 100 trials; exactly 50 tasks each time)
- [X] T116 [P] Write the k6 script `tests/load/budgets.js` (constitution VII: 500 req/s mixed read/write on 1 vCPU, p95 ≤ 25 ms, p99 ≤ 100 ms; RSS from `/metrics` ≤ 30 MiB idle and ≤ 64 MiB under load; start → ready ≤ 1 s)
- [X] T117 [P] Write `scripts/check-ui-budget.sh` (initial JavaScript ≤ 50 KB gzip from the build output) and add a Lighthouse CI run (`@lhci/cli`, performance ≥ 95) to `just perf`
- [X] T118 [P] Write `scripts/compare-budgets.sh`: fail on a regression > 10% against the `main` baseline stored as a CI artifact; call it from `just perf` and `.github/workflows/ci.yml`
- [X] T119 Set coverage and mutation thresholds in the `justfile` `test` recipe: `cargo-llvm-cov` ≥ 90% lines for `domain` and `features`, ≥ 80% overall; `cargo-mutants` on `domain` ≥ 80%; exclude `testkit` (`--exclude testkit`) from coverage and mutation runs
- [X] T120 Complete the `justfile` `image-check` recipe: Trivy with zero HIGH or CRITICAL findings, image ≤ 25 MB, `container-structure-test` with `tests/container/structure-test.yaml`
- [X] T121 [P] Create `specs/001-tasklists-tracer/walkthroughs.md` with a results table for SC-006 and SC-009 (date, participants, successes, problems observed)
- [X] T122 [P] Write the query-plan test in `crates/repository/tests/query_plans.rs` (Principle VII: each query index-backed): connect with `enable_seqscan=off` set through `PgConnectOptions::options` (a connection setting, not SQL); for every file in `crates/repository/queries/`, read its text at run time and run it behind the prefix in `tests/queries/explain_prefix.sql` through `sqlx::raw_sql` (simple query protocol: a prepared statement with `$n` and no bound values is rejected) (`EXPLAIN (GENERIC_PLAN, FORMAT JSON)`, PostgreSQL 16+, so no parameter values are needed) on a database filled by `testkit` builders; fail on any `Seq Scan` node, without naming tables in Rust. New query files are picked up automatically; `tests/queries/` is not checked (test counts may scan)
- [X] T123 [P] Create `specs/001-tasklists-tracer/checklists/asvs-l1.md`: one row per OWASP ASVS 5.0 Level 1 requirement with status `Met` (linked to the test, config, or header that proves it, e.g. `crates/api/tests/static_files.rs` for security headers, `crates/api/tests/problems.rs` for the body limit), `Not applicable` (with the reason, e.g. authentication and sessions: the feature has no sign-in, FR-021), or `Gap` (each gap becomes a task before merge)
- [X] T124 Run every `just` recipe in [quickstart.md](quickstart.md#5-automated-validation) and the manual checks in sections 2–4; all exit `0`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies
- **Foundational (Phase 2)**: depends on Setup; blocks all user stories
- **US1 (Phase 3)**: depends on Foundational
- **US2 (Phase 4)**: depends on US1 (status changes act on tasks that US1 creates and shows)
- **US3 (Phase 5)**: depends on US1 (records lists created and opened in US1's pages); does not
  depend on US2
- **Polish (Phase 6)**: depends on all stories

### Story Order

```text
Setup → Foundational → US1 (MVP, tracer) ─┬─→ US2 ─┐
                                          └─→ US3 ─┴─→ Polish
```

US2 and US3 touch different files except `ui/messages/en.json` (append-only); they can run in
parallel after US1.

### Within Each Story

- Tests first; run them and confirm they fail (Principle III)
- Domain → ports → migrations and queries → repository → features → API → UI
- `cargo sqlx prepare` after every query change
- Run the story's E2E suite before moving on

---

## Parallel Examples

### User Story 1: tests

```text
Task: "Property tests for title rules in crates/domain/tests/title_properties.rs"
Task: "Property tests for TaskList::add_task in crates/domain/tests/task_list_properties.rs"
Task: "Concurrency tests in crates/repository/tests/concurrency.rs"
Task: "Idempotency tests in crates/repository/tests/idempotency.rs"
Task: "HTTP tests for lists in crates/api/tests/lists_http.rs"
Task: "Rate-limit tests in crates/api/tests/rate_limit.rs"
Task: "Component tests in ui/tests/CreateListForm.test.ts and ui/tests/AddTaskForm.test.ts"
Task: "E2E tests in ui/e2e/us1.spec.ts"
```

### User Story 1: implementation

```text
Task: "Migrations 0001, 0002, 0003 in crates/repository/migrations/"
Task: "US1 query files in crates/repository/queries/"
Task: "Use cases create_list.rs, get_list.rs, add_task.rs in crates/features/src/"
Task: "Sliding-window limiter in crates/api/src/rate_limit.rs"
Task: "CreateListForm.svelte, AddTaskForm.svelte, TaskItem.svelte in ui/src/lib/components/"
```

### User Story 2

```text
Task: "Property tests in crates/domain/tests/task_status_properties.rs"
Task: "Repository tests in crates/repository/tests/status_cas.rs"
Task: "HTTP tests in crates/api/tests/status_http.rs"
Task: "Component tests in ui/tests/TaskItem.test.ts"
```

### User Story 3

```text
Task: "Unit tests in ui/tests/your-lists.test.ts"
Task: "Component tests in ui/tests/YourLists.test.ts"
Task: "E2E tests in ui/e2e/us3.spec.ts"
```

---

## Implementation Strategy

### MVP First (US1 only)

1. Complete Phase 1 (Setup) and Phase 2 (Foundational)
2. Complete Phase 3 (US1): the tracer through every layer, in containers
3. **Stop and validate**: all 23 US1 scenarios pass; quickstart sections 1–3 pass
4. Demo

### Incremental Delivery

1. Setup + Foundational → skeleton serves `/health/ready` and the UI shell
2. US1 → tracer and MVP
3. US2 → status changes and conflicts
4. US3 → "Your lists"
5. Polish → budgets and all CI gates green

### Commits

- Commit after each task or logical group, using Conventional Commits
  (e.g. `test(repository): add concurrency tests for add_task`)
- Commit failing tests separately from the code that makes them pass

---

## Notes

- [P] tasks touch different files and have no dependency on unfinished tasks
- [Story] labels map tasks to user stories for traceability
- Test-only SQL (row counts, lookups, plan checks) lives in `crates/repository/tests/queries/*.sql`, loaded with `sqlx::query_file!`, and is used only by `crates/repository/tests/`; no SQL strings or table names in Rust test code (Principle IX). Tests outside `repository` check stored state through the public API
- Test data comes from the `testkit` crate and the `builders.ts` helpers; no literal titles or IDs in tests (Principle IX)
- Test names follow scenario IDs (`us<N>_<NN>_<slug>`), so each acceptance scenario maps to one
  test (Principle III)
- Invariants I1–I9 come from [data-model.md](data-model.md#invariants); the TLA+ model already
  checks I1–I8 and runs again in CI (`just tlc`)

---

## Phase 7: Convergence

**Purpose**: Gaps found by `/speckit-converge` (scope: US1, T001–T089); constitution findings first

- [X] T125 CRITICAL: Define problem types once: list every problem `type` URI (including the generic `about:blank` types used for unknown routes) in `openapi/openapi.yaml` (e.g. an `enum` on `Problem.type`), add a test in `crates/api/tests/` asserting it equals `api::problem_types::ALL`, and generate the UI slugs and base URI into `ui/src/lib/generated/` from the OpenAPI document instead of the hand-written list in `ui/src/lib/problems.ts` per Constitution IX (Error identifiers) (contradicts)
- [X] T126 CRITICAL: Keep runtime config defaults only in `Config`: remove `${LOG_LEVEL:-info}` from `compose.yaml`, forward every API variable to the `api`, `api-test`, and `api-contract` services as `${VAR:-}` (empty counts as unset), and list the API variables in `.env.example` without values so `.env` no longer restates defaults that compose never passed through per Constitution IX (Runtime config) (contradicts)
- [X] T127 CRITICAL: Bound metric label cardinality in `crates/api/src/telemetry.rs`: map the request method to the standard methods plus `other`, with a failing test first that sends requests with arbitrary extension methods and asserts the `/metrics` series count stays fixed per Constitution VII (bounded caches) (contradicts)
- [X] T128 CRITICAL: Replace the blank-title literal `"   "` copied across `crates/api/tests/lists_http.rs`, `crates/features/tests/create_list.rs`, `ui/e2e/us1.spec.ts`, and `ui/tests/graphemes.test.ts` (and the `""` title in `crates/api/tests/rate_limit.rs`) with builders: `testkit::a_blank_title()` and `aBlankTitle()` in `ui/tests/builders.ts` and `ui/e2e/helpers/builders.ts` per Constitution IX (Test data) (contradicts)
- [X] T129 CRITICAL: Move the `/proc/self/status` read in `crates/api/src/telemetry.rs` `metrics_endpoint` off the async worker thread (`tokio::task::spawn_blocking` or `tokio::fs`) per Constitution VII (blocking work) (contradicts)
- [X] T130 CRITICAL: Name the numeric literals in `crates/testkit/src/lib.rs` (SplitMix64 shifts and multipliers, the UUID byte split, the edge-case interleave step, the whitespace weight, the inner-length margin) as constants per Constitution IX (Magic numbers) (contradicts)
- [X] T131 Build the API image for `linux/arm64` from the same Dockerfile: choose the musl target from `TARGETARCH` in the `rust-chef`, `rust-build`, and runtime stages, add `aarch64-unknown-linux-musl` to `rust-toolchain.toml`, and check `docker buildx build --platform linux/arm64` per plan: Target Platform (partial)
- [X] T132 Record the U+0000 title rule in the feature artifacts: run `/speckit-clarify` so `spec.md` (FR-002 or Edge Cases) and `data-model.md` (`ListTitle`, `TaskTitle`) state that titles containing U+0000 are rejected with `422` `validation-failed` code `invalid-character`, and add the code to `contracts/openapi.yaml` as the design record per FR-002, US1/AC3, US1/AC8 (unrequested)
- [X] T133 Align the documented middleware order with the code: T037 lists security headers innermost, but T025 requires them on every response (including `413` and `408`), so the implementation runs them outermost; state the implemented order (security headers → request ID → trace → problem bodies → timeout → body limit → cache headers → metrics → routes) in research.md R9 per plan: T037 middleware order (contradicts)

---

## Phase 8: Convergence

**Purpose**: Gaps found by `/speckit-converge` (scope: US2, T090–T105); constitution findings first

- [X] T134 CRITICAL: Replace the malformed-ID literal `"not-a-uuid"` copied across `crates/api/tests/lists_http.rs` and `crates/api/tests/status_http.rs` with a builder, `testkit::a_malformed_id()` per Constitution IX (Test data) (contradicts)
- [X] T135 Give every rejected status change a next step: extend `changed_by_another_user` in `ui/messages/en.json` with what to do next (e.g. "Change it again if needed."), and map `task-not-found` on a status change to a message that says to reload the list instead of the generic `request_rejected`; cover both in `ui/tests/TaskItem.test.ts` per SC-005 (partial)
- [X] T136 Add a status-change case to `crates/repository/tests/storage_failure.rs`: database stopped → `StorageUnavailable`; after restart the task keeps its status and version and no key row exists (checked with `tests/queries/count_idempotency_keys.sql`); rename `us2_06_database_stopped_is_503_and_the_status_is_kept` in `crates/api/tests/status_http.rs` to what it asserts (`503` with `Retry-After`) per FR-019, US2/AC6 (partial)
- [X] T137 Extend `crates/api/tests/log_privacy.rs` with a status change that returns `200` and one that returns `412`, asserting no list ID appears in the logs per FR-022 (partial)
- [X] T138 Align the version range with storage: set `Version::MAX` to the largest value the `tasks.version` `integer` column holds, update `maximum` of `Task.version` and the `If-Match` pattern in `openapi/openapi.yaml` (and the design copy in `contracts/openapi.yaml`), and keep `crates/api/tests/limits_match_openapi.rs` asserting both against `Version::MAX` per data-model `Version` (contradicts)

---

## Phase 9: Convergence

**Purpose**: Gaps found by the second `/speckit-converge` pass (scope: US2, T090–T105, with Phase 8); constitution findings first

- [X] T139 CRITICAL: Remove the `.expect("i32::MAX is positive")` from `Version::MAX` in `crates/domain/src/task.rs` (e.g. build it with `NonZeroU32::MIN.saturating_add(i32::MAX.unsigned_abs() - 1)`), so the domain crate holds no `expect` even in a const context; Clippy's `expect_used` skips const items, so `just lint` did not catch it per Constitution IV (contradicts)
- [X] T140 Pin the upper version boundary in tests: assert `Version::new(Version::MAX.get()) == Ok(Version::MAX)` in `crates/domain/tests/task_status_properties.rs`, and add a status change with `If-Match` set to `Version::MAX` in `crates/api/tests/status_http.rs` that returns `412` `task-changed` (not `400`), so a `<=` → `<` change in `Version::new` fails a test per data-model `Version` (partial)
- [X] T141 Update the comment above the compare-and-set in `crates/repository/src/pg_task_list_repository.rs`: every `Version` now fits the `integer` column, so only `Version::MAX` (no successor) skips the update and reads as stale per research R4 (partial)

---

## Phase 10: Deferred to Deployment

**Purpose**: OWASP ASVS 5.0 Level 1 gaps from T123 (`checklists/asvs-l1.md`). Decision (2026-12-05): defer all of them to the deployment work; they do not block merging 001

- [ ] T142 Terminate TLS in front of the API for every external-facing service, TLS 1.2 and 1.3 only, with publicly trusted certificates per ASVS V12.1.1, V12.2.1, V12.2.2 (deferred to deployment)
- [X] T143 Send `Strict-Transport-Security` with `max-age` ≥ 1 year on HTTPS responses, at the TLS terminator or in `crates/api/src/app.rs`, per ASVS V3.4.1 (deferred to deployment)
- [X] T144 Restrict `/metrics` to the metrics scraper (e.g. a separate internal port or a network rule), and document who may read it, per ASVS V8.2.1 (deferred to deployment)
- [X] T145 Require `scram-sha-256` password authentication for PostgreSQL in every deployed environment (e.g. `POSTGRES_INITDB_ARGS=--auth=scram-sha-256` and `password_encryption`), per ASVS V11.4.1 (deferred to deployment)
- [X] T146 Serve `text/html` and `/metrics` with `charset=utf-8` in `Content-Type`, per ASVS V4.1.1 (deferred to deployment)
- [X] T147 Add a test that `..` and encoded `%2e%2e` segments cannot read files outside the UI directory served by `crates/api/src/static_files.rs`, per ASVS V5.3.2 (deferred to deployment)
- [X] T148 Stop API responses rendering when opened directly: e.g. CSP `sandbox` on `/api/` responses or a `Sec-Fetch-Dest` check, per ASVS V3.2.1 (deferred to deployment)
- [X] T149 Record a decision on the list ID in the URL (FR-021, FR-022): accepted risk with the current mitigations (`Referrer-Policy: no-referrer`, paths kept out of logs), or a design change, per ASVS V14.2.1 (deferred to deployment)
- [X] T150 Document time frames for fixing vulnerable and updating outdated dependencies, and check `cargo-deny` and Trivy findings against them, per ASVS V15.1.1, V15.2.1 (deferred to deployment)
- [X] T151 Upgrade `@sveltejs/kit` to 3.1.1 or later and delete the CVE-2026-128120 entry from `.trivyignore.yaml` before it expires on 2027-03-01; the ignore holds only while remote functions stay off in `ui/svelte.config.js` (deferred to deployment)
- [ ] T152 Confirm the CI budget baseline end to end once the repository has a remote: a successful `main` run uploads the `perf-budgets` artifact, and the next pull request downloads it to `target/perf-baseline/summary.json` and logs the per-metric comparison from `scripts/compare-budgets.sh` (T118 was verified locally only) per Constitution VII (deferred to deployment). Update (T048): on pull requests the baseline is main's image measured on the same runner; the artifact is the fallback
- [X] T153 Treat a claim that conflicts with an expired row the sweeper deletes in between as a new request: in `crates/repository/src/idempotency.rs`, read the stored row with `fetch_optional` and retry the claim once if it is gone, instead of `fetch_one` returning `RowNotFound` (503) per research R3 and code review of `idempotency.rs:~54` (deferred)
- [X] T154 Decide how `rememberList` handles two tabs writing at once: the read-modify-write on `localStorage` in `ui/src/lib/your-lists.ts` can drop one entry; accept it and document it, or re-read before writing or listen for the `storage` event, per code review of `your-lists.ts:~99` (deferred)
- [X] T155 Decide and document the validation precedence in `crates/api/src/routes/tasks.rs`: the body is checked before `If-Match` and the path IDs, so a request with no `If-Match` and a bad body gets `400`, not `428`; record the order in research R4 and pin it in `crates/api/tests/status_http.rs` per code review of `routes/tasks.rs:~81` (deferred)
- [X] T156 Reject a second `Idempotency-Key` header as `malformed-request` in `crates/api/src/extract.rs`, as a duplicate `If-Match` already is; today the extra header is ignored, per code review of `extract.rs:~33` (deferred)
- [X] T157 Return a clear terminal problem (or document the limit) for a task at `Version::MAX`: it can never change status, and the compare-and-set in `crates/repository/src/pg_task_list_repository.rs` answers `412` `task-changed` with `currentTask` at the same version, so a client retries forever, per research R4 and code review of `pg_task_list_repository.rs:~143` (deferred)
- [ ] T173 Check medium and low npm findings and dependency age against the `SECURITY.md` time frames, e.g. a Trivy report of every severity in `just lint` that fails only past each window, plus a monthly update routine (e.g. Dependabot, once decided), per ASVS V15.2.1

## Phase 11: SonarQube Findings

**Purpose**: Open findings from the SonarQube scan of 2026-12-05 16:43 (`just sonar`). The quality gate fails on 5 new findings (new findings = 0 required). Fix T158–T164; record T165–T169 as exceptions with reasons in `sonar-project.properties` (`sonar.issue.ignore.multicriteria`), so they stay reviewable in the repository. Re-scan when done; the gate MUST pass

- [X] T158 Make the assertion in `ui/tests/AddTaskForm.test.ts:101` ("shows list not found on 404") explicit, e.g. `expect(await screen.findByText(m.list_not_found())).toBeVisible()`, per SonarQube typescript:S2699 (BLOCKER)
- [X] T159 Remove the `void` operator in `countGraphemes` (`ui/src/lib/graphemes.ts:7`): count segments without an unused loop variable, e.g. `Array.from(segmenter.segment(text.trim())).length`, per SonarQube typescript:S3735 (HIGH)
- [X] T160 Split the 104-character line at `crates/api/src/server.rs:32` to 100 characters or fewer, per SonarQube community-rust:LineLength and `rustfmt.toml` `max_width` (new code)
- [X] T161 Split the 110-character line at `crates/api/src/server.rs:140` to 100 characters or fewer, per SonarQube community-rust:LineLength (new code)
- [X] T162 Split the 102-character line at `crates/api/src/app.rs:89` to 100 characters or fewer, per SonarQube community-rust:LineLength (new code)
- [X] T163 Split the 111-character line at `crates/api/src/telemetry.rs:85` to 100 characters or fewer, per SonarQube community-rust:LineLength (new code)
- [X] T164 Replace `!(tasksPerList <= MAX_TASKS_PER_LIST)` at `tests/load/budgets.js:91` with an explicit check that keeps the missing-limit case: `Number.isNaN(MAX_TASKS_PER_LIST) || tasksPerList > MAX_TASKS_PER_LIST`, per SonarQube javascript:S1940 (new code)
- [X] T165 Record a SonarQube exception for javascript:S8786 at `tests/load/budgets.js:35`: the regex reads `maxItems` once from the trusted, small `openapi/openapi.yaml` when k6 starts (new code)
- [X] T166 Record a SonarQube exception for typescript:S8786 at `ui/scripts/pseudo-locale.ts:68`: `/(\{[^}]*\})/` runs in linear time and only at build time on the project's own message catalog
- [X] T167 Record a SonarQube exception for javascript:S5332 in `tests/load/**`: k6 calls the API inside the compose network over HTTP by design; TLS is T142
- [X] T168 Record a SonarQube exception for typescript:S1607 at `ui/e2e/pseudo-locale.spec.ts:28`: the conditional `test.skip` already gives its reason ("runs only in `just e2e-pseudo`")
- [X] T169 Record a SonarQube exception for Web:PageWithoutTitleCheck at `ui/src/app.html`: each route sets its own `<title>` through `svelte:head`; a template title would duplicate it
- [X] T170 Catch lines over 100 characters in `just lint` before SonarQube does (`rustfmt` does not split string literals): add a check (e.g. a Clippy lint or a short script) that fails on Rust lines longer than `rustfmt.toml` `max_width`, per Constitution Tooling parity

## Phase 12: CI Findings

**Purpose**: Findings from the first runs of the parallel CI on GitHub (PR #1, 2026-12-05)

- [X] T171 Add an unmeasured warm-up to `tests/load/budgets.js`: 10 s at the same 500 req/s mix before the measured 30 s, with every budget threshold (latency, checks, dropped iterations) on the `load` scenario only and the list-capacity check counting both phases; CI run 47544647853 failed gate 9 at p95 37 ms on a cold runner and passed at 0.93 ms on re-run, per Constitution VII budgets (no budget change)
- [X] T172 Reconcile `specs/001-tasklists-tracer/contracts/openapi.yaml` with `openapi/openapi.yaml` (e.g. `413` responses, the U+0000 wording) and add a check to `just lint` that fails when the two copies differ, so the spec copy cannot drift again, per Constitution Tooling parity

## Phase 13: Formal and Stateful Verification

**Purpose**: Recommendations from the formal-methods research (2026-12-05). The Schemathesis stateful phase in CI gate 7 already runs (CI run 47558759161: 138 scenarios, 9 inferred links, 8 covered); make its links explicit where inference misses state, and prove it catches a stateful bug

- [X] T174 Make the gate 7 stateful phase verify version and list state per Constitution Principles III and VI: list the 9 links Schemathesis infers today and the one it never covers (`just contract` report), add explicit OpenAPI `links` in `openapi/openapi.yaml` only where inference misses state (e.g. the task version from `addTask` or `getList` into `setTaskStatus` `If-Match`), copy the file to `contracts/openapi.yaml`, and confirm with a temporarily planted bug (e.g. `setTaskStatus` ignoring `If-Match`) that the stateful phase fails, then passes once the bug is removed

## Phase 14: Convergence

- [X] T175 Close the last clause of T174 without Python: plant the stale `If-Match` bug in `crates/features/src/set_task_status.rs` (answer 200 with the unchanged task), run `cargo test -p features --test set_task_status us2_04` and `cargo test -p api --test status_http us2_04`, confirm both fail, revert the bug, confirm both pass; state in `tests/contract/schemathesis.toml` comments that gate 7 checks schema conformance only and that stale `If-Match` semantics are pinned by these Rust tests; add no new test, check, or Python per Constitution III and VI (partial)
