# Research: Tasklists Tracer

**Feature**: `001-tasklists-tracer` | **Date**: 2026-12-05 | **Plan**: [plan.md](plan.md)

Each entry resolves one open design question for this feature.
The stack itself is fixed by the constitution (v3.3.4); entries below only decide how to use it.

## R1. List address format (FR-022, SC-007)

- **Decision**: List IDs are UUIDv4 (122 random bits from the OS random source), shown in the
  address as the canonical hyphenated form, e.g. `/lists/3f2b8c1e-…`. Task IDs stay UUIDv7.
- **Rationale**:
  - FR-022 requires that an address cannot be worked out from another address or from creation
    order.
  - UUIDv7 puts a millisecond timestamp in the first 48 bits. Common generators also put a
    counter in the next bits to keep IDs ordered within one millisecond, so two lists created in
    the same millisecond can differ only in that counter. That makes the next address guessable.
  - UUIDv4 has no timestamp and no counter. 122 random bits make SC-007 (0 hits in 1,000,000
    guesses against 10,000 lists) hold by a wide margin: expected hits ≈ 10⁶ × 10⁴ / 2¹²² ≈ 0.
  - Task IDs never act as a secret: every task address also contains the list ID. UUIDv7 keeps
    task inserts index-friendly, as the constitution intends.
- **Alternatives considered**:
  - UUIDv7 for lists: rejected; leaks creation time and may be counter-based (above).
  - UUIDv7 primary key plus a separate random slug: rejected; two IDs per list, more code, no gain.
  - Short random codes (e.g. 8 characters): rejected; 48 bits or less is guessable at scale.
- **Decision on the list ID in the URL (T149, ASVS V14.2.1): accepted risk.** FR-021 puts the
  list ID in the address, so it appears in the URL; no design change. Mitigations in force:
  - Unguessable ID: UUIDv4 from the OS random source (above; `RandomListIds` in
    `crates/api/src/system.rs`).
  - Never sent as a referrer: `Referrer-Policy: no-referrer` on every response
    (`REFERRER_POLICY` in `crates/api/src/app.rs`).
  - Kept out of logs and metrics: the trace span and metric labels carry the route template,
    never the path (`request_span`, `route_label` in `crates/api/src/telemetry.rs`; pinned by
    `crates/api/tests/log_privacy.rs`).
  - Residual risk: browser history, bookmarks, and a copied address expose the ID. That is the
    sharing model of FR-021.
- **Constitution impact**: complies with the v3.3.1 IDs standard: UUIDv7 by default, UUIDv4 for
  IDs that act as access secrets.

## R2. Task order and the 100-task limit under concurrency (FR-010, FR-016, FR-023)

- **Decision**: Each list row holds `task_count`. Adding a task runs in one transaction:
  1. Lock the list row (`SELECT … FOR UPDATE`).
  2. If no row → not found. If `task_count = 100` → list full.
  3. Insert the task with `position = task_count + 1`.
  4. Set `task_count = task_count + 1`.
- **Rationale**:
  - The row lock makes concurrent adds to one list run one after another. Positions stay unique
    and contiguous (1..n), and the 100-task check cannot be raced (US1 scenario 22).
  - Adds to different lists do not block each other.
  - Order "as stored" is the position, not a timestamp. Two adds in the same millisecond still
    get a defined order.
  - `UNIQUE (list_id, position)` and `CHECK (task_count BETWEEN 0 AND 100)` back the rule in the
    database.
- **Alternatives considered**:
  - Order by `created_at` or UUIDv7: rejected; ties within one millisecond, and no cap check.
  - `SERIALIZABLE` isolation with retries: rejected; retry loops cost more CPU than one row lock
    at this scale.
  - Count tasks with `COUNT(*)` on each add: rejected; needs the same lock and an extra scan.
- **Formal model**: `formal/Tasklists.tla` models the lock and checks the position and limit
  invariants (see R11).

## R3. Duplicate submissions (FR-015)

- **Decision**: Every write request carries an `Idempotency-Key` header (UUID). It is required
  on `POST /lists`, `POST /lists/{listId}/tasks`, and `PUT …/status`; a missing key → `400`.
  The server stores each key with a fingerprint of the request and the response, in the same
  transaction as the change:
  1. `INSERT INTO idempotency_keys … ON CONFLICT DO NOTHING` as the first statement.
  2. If the insert succeeds: apply the change and save the response, then commit.
  3. If the key exists: wait for the other transaction (the unique index blocks until it
     commits or rolls back), then:
     - same fingerprint → return the stored response (status and JSON body). The body is kept
       in a `jsonb` column, so a replay is the same JSON value, not the same bytes: key order
       and whitespace may differ;
     - different fingerprint → `422` `idempotency-key-reused`. The fingerprint covers method,
       path, body, and the `If-Match` value when present, so a status change under another
       version is a different request.
  4. If the request is rejected (`404`, `409`, `412`, `422`) or the transaction fails (`503`):
     the transaction rolls back, the key row with it, so a retry with the same key runs again.
     Only successful responses are stored.
- **UI rule**: generate a new key when the user submits new text; reuse the key when the user
  resubmits the same text after a failure or a lost response.
- **Retention**: keys expire after 24 hours (`IDEMPOTENCY_TTL_HOURS`); a background task
  deletes expired keys every `IDEMPOTENCY_SWEEP_INTERVAL_SECONDS` in batches of at most
  `IDEMPOTENCY_SWEEP_BATCH_SIZE` rows (R12).
- **Rationale**: a lost response followed by a retry is indistinguishable from a double click at
  the HTTP level. Only a key shared by both requests makes "store once" provable. Storing the
  key in the same transaction keeps change and key consistent.
- **Alternatives considered**:
  - Disable the button while saving (UI only): kept as a convenience, rejected as the guarantee;
    it does not cover lost responses.
  - Deduplicate by title within a time window: rejected; conflicts with FR-008 (repeated titles
    are separate tasks).
  - Optional key: rejected; FR-015 must hold for every client.

## R4. Concurrent status changes (FR-017 to FR-020)

- **Decision**: Optimistic concurrency per task.
  - Each task has `version` (starts at 1, +1 per status change).
  - `GET /lists/{listId}` returns each task's `version`.
  - `PUT /lists/{listId}/tasks/{taskId}/status` requires `If-Match: "<version>"`.
  - The update is a compare-and-set: `UPDATE … SET status = $s, version = $next
    WHERE id = $t AND list_id = $l AND version = $v`, where `$next` is `Version::next` of `$v`
    (the +1 rule stays in the domain; Principle IV).
  - 0 rows updated → read the task: missing → `404`; otherwise → `412` with the current task
    in the problem body, so the UI shows the current status and the notice (FR-018).
  - Missing `If-Match` → `428`.
  - Validation order of `PUT …/status`; a request with several faults gets the first problem:
    1. rate limit (`429`)
    2. `Idempotency-Key` missing (`400` `idempotency-key-missing`), repeated or not a UUID
       (`400` `malformed-request`)
    3. body not a JSON object, unknown field, or unknown status (`400` `malformed-request`)
    4. malformed `listId` or `taskId` (`400` `malformed-request`)
    5. `If-Match` missing (`428`); repeated or malformed (`400` `malformed-request`)
    6. task lookup and compare-and-set (`404`, `412`)

    So no `If-Match` plus a bad body is `400`, not `428`. `428` says "send the precondition";
    a client with a broken request fixes the request first. Pinned in
    `crates/api/tests/status_http.rs`.
  - `Idempotency-Key` and `If-Match` are each sent once. A repeated header is `400`
    `malformed-request`: the server does not pick one of several values.
  - Limit: `Version::MAX` is `i32::MAX` (2,147,483,647), the largest value of the `integer`
    column. A task at `Version::MAX` has no next version, so a change answers `412`
    `task-changed` with `currentTask` at the same version. Accepted, not handled: reaching it
    takes 2,147,483,646 accepted changes to one task. At the limit of 30 writes per minute per
    client address (R5), one address needs over 130 years; the UI never retries a `412`
    by itself. No terminal problem type exists. If a deployment drops the rate limit: widen
    the column and `Version` first.
- **Rationale**:
  - Matches constitution Principle VI exactly.
  - A version counter, not the status, decides staleness. US2 scenario 5 (task changed and
    changed back) is rejected even though the status is the same.
  - The retry of a status change after a lost response reuses its `Idempotency-Key` (R3), so it
    replays the stored `200` instead of failing with `412`.
- **Alternatives considered**:
  - Compare current status instead of version: rejected; misses US2 scenario 5.
  - Last write wins: rejected by the spec clarification and Principle VI.
  - `updated_at` as version: rejected; clock resolution and ties.

## R5. Rate limit (FR-024, SC-008)

- **Decision**: In-process sliding-window log in the API layer.
  - Key: client network address. By default the socket peer address; if
    `RATE_LIMIT_CLIENT_IP_HEADER` is set (e.g. `X-Forwarded-For`), the last entry in that
    header, the one the trusted proxy appended, if it parses as an IP address; otherwise the
    socket peer. Entries to its left come from the client and are ignored, so a client cannot
    pick a fresh bucket or grow the key table with long values. Unset in production compose;
    set only in the `test` and `perf` profiles.
  - Per key: a ring buffer of the timestamps of the last 30 accepted writes.
    Accept if fewer than 30 fall inside the last 60 seconds.
  - On reject: `429`, `Retry-After: <seconds>`, problem type `rate-limited` with
    `retryAfterSeconds` = oldest timestamp + 60 s − now, rounded up.
  - Applies to `POST` and `PUT` only; reads are not limited.
  - Every write request counts, including retries.
  - Memory bound: at most 10,000 keys (`RATE_LIMIT_MAX_CLIENTS`); a sweep every 60 s drops keys
    with no write in the last 60 s; if still full, the least recently active key is dropped.
    Worst case ≈ 10,000 × 30 × 8 bytes ≈ 2.4 MB.
  - Limits come from `Config` (`RATE_LIMIT_MAX_CHANGES=30`, `RATE_LIMIT_WINDOW_SECONDS=60`).
- **Rationale**:
  - "30 changes in any 60-second window" is a sliding window. Token buckets (e.g. GCRA) refill
    continuously and would accept more than 30 within 60 s when requests are spread out, which
    fails SC-008.
  - In-process state costs no database round trip and fits the CPU and memory budgets.
- **Constraint**: one API replica. With several replicas each would count separately; a shared
  store would be needed. Recorded in the plan.
- **Alternatives considered**:
  - `governor` crate (GCRA): rejected; burst-and-refill semantics differ from the spec.
  - Counter table in PostgreSQL: rejected; a write per request, contention, latency budget.
  - Reverse proxy limit (e.g. nginx `limit_req`): rejected; extra container, leaky-bucket
    semantics, no problem+json body.

## R6. Title rules (FR-002 to FR-008)

- **Decision**:
  - Trim with Unicode whitespace rules (`str::trim`) before checking and storing.
  - Count length in extended grapheme clusters (`unicode-segmentation`); "é" and "👍" → 1.
  - Limits are domain constants: `ListTitle::MAX_GRAPHEMES = 100`,
    `TaskTitle::MAX_GRAPHEMES = 200`, `TaskList::MAX_TASKS = 100`.
  - The OpenAPI schema states the limits as `x-max-graphemes` (titles) and `maxItems` (tasks).
    It does not use `maxLength`: JSON Schema counts code points, and one grapheme can be many
    code points (e.g. "👨‍👩‍👧" is 5), so `maxLength` would reject valid titles.
  - A Rust test reads `openapi.yaml` and asserts each `x-max-graphemes` and `maxItems` equals its
    domain constant (Principle IX).
  - The UI counts with `Intl.Segmenter` (granularity `grapheme`) for the live counter; the server
    stays authoritative.
  - Request bodies are capped at 16 KiB, which bounds any title's byte size.
- **Rationale**: grapheme clusters are "characters as the user sees them" (FR-002).
- **Alternatives considered**:
  - Count bytes or code points: rejected; fails US1 scenario 10.
  - Normalize to NFC before storing: deferred; not required by the spec, and grapheme counting
    already treats composed and decomposed "é" as 1.

## R7. API shape and errors (Principle VI)

- **Decision**:
  - `POST /api/v1/lists` → `201`, `Location`, body: list with empty `tasks`.
  - `GET /api/v1/lists/{listId}` → `200`, body: list with all tasks (≤ 100), strong `ETag` over
    the body.
  - `POST /api/v1/lists/{listId}/tasks` → `201`, `Location`, body: task.
  - `PUT /api/v1/lists/{listId}/tasks/{taskId}/status` → `200`, body: task.
  - Errors are RFC 9457 problem details. Type URIs live in one module
    (`api::problem_types`) under `https://tasklists.example/problems/`:

    | Type | Status | Spec |
    |------|--------|------|
    | `validation-failed` (with `errors[]`: field, code, limit) | 422 | FR-003, FR-004, FR-006, FR-007 |
    | `malformed-request` (bad JSON, unknown field, bad ID, bad or repeated header) | 400 | Principle VI |
    | `idempotency-key-missing` | 400 | FR-015 |
    | `idempotency-key-reused` | 422 | FR-015 |
    | `list-not-found` | 404 | FR-012 |
    | `task-not-found` | 404 | FR-018 |
    | `list-full` | 409 | FR-023 |
    | `precondition-required` | 428 | FR-018 |
    | `task-changed` (with `currentTask`) | 412 | FR-018 |
    | `rate-limited` (with `retryAfterSeconds`) | 429 | FR-024 |
    | `storage-unavailable` | 503 | FR-013, FR-014, FR-019 |

  - Validation codes: `required`, `too-long`, `invalid-character` (title contains U+0000,
    which PostgreSQL `text` cannot store; FR-030).
- **Rationale**: one resource per user action; no collection endpoint is needed. The list's
  tasks are an embedded array bounded by `maxItems: 100`, so Principle VI's pagination rule does
  not apply (no unbounded collection exists).
- **Alternatives considered**:
  - `GET /lists/{listId}/tasks` with cursor pagination: rejected for this feature; the list page
    always needs all ≤ 100 tasks, so paging adds a round trip and UI state for no benefit.
  - `PATCH` for status: rejected; `PUT` of a single field is simpler and idempotent.

## R8. Storage failures (FR-013, FR-014, FR-019)

- **Decision**:
  - Pool acquire timeout 2 s; statement timeout 2 s (`SET statement_timeout` per connection).
  - Any connection, timeout, or I/O error from the repository maps to `503`
    `storage-unavailable` with `Retry-After: 5`. Transactions roll back, so nothing is stored.
  - `/health/ready` returns `503` while the database is unreachable.
  - The UI keeps the entered text (or previous status) and offers "Try again", reusing the same
    `Idempotency-Key`.
  - E2E tests simulate failure by stopping the database container (`docker compose stop db`)
    and starting it again.
- **Rationale**: one error path for all storage failures keeps the UI rule simple and testable
  against the real stack.
- **Alternatives considered**: fault-injection flag in the API: rejected; test-only code paths
  in production images.

## R9. UI architecture (US1–US3)

- **Decision**:
  - SvelteKit with `adapter-static`; home page prerendered; `/lists/[listId]` rendered in the
    browser from the prerendered app shell (`fallback: 'index.html'`).
  - The API process serves the UI build (`tower-http` `ServeDir`) with precompressed Brotli and
    gzip files produced at build time, and falls back to `index.html` for unknown non-API paths.
  - Hashed assets under `/_app/immutable/` → `Cache-Control: public, max-age=31536000,
    immutable`; `index.html` → `no-cache`. A missing hashed asset (e.g. requested by a stale
    page after a redeploy) → `404`, never the `index.html` fallback, so no HTML is cached as
    immutable.
  - API client: types from `openapi-typescript`, calls via `openapi-fetch`.
  - Limits: a constants module generated from `openapi.yaml` at build time
    (`ui/src/lib/generated/limits.ts`).
  - Text: Paraglide JS, `ui/messages/en.json`; pseudo-locale `en-XA` generated at build time
    from `en.json` and selected with `?lang=en-XA` for the E2E pseudo-locale run.
  - CSP: SvelteKit `kit.csp` in `hash` mode, so inline bootstrap scripts carry hashes;
    no `unsafe-inline`.
  - Middleware order in `crates/api/src/app.rs`, outermost first: security headers (CSP,
    `X-Content-Type-Options`, `Referrer-Policy`, `Strict-Transport-Security`) → request ID → trace → metrics → problem
    bodies → timeout (`408`) → body limit (`413`) → cache headers → routes. Metrics sit outside
    the timeout and body limit, so `408` and `413` are counted. Security headers
    are outermost so every response carries them, including `413` and `408` produced by inner
    layers (supersedes the order in task T037).
  - Header decisions (ASVS 5.0 L1, T143, T146, T148):
    - `Strict-Transport-Security: max-age=31536000` on every response. Browsers ignore it over
      plain HTTP (RFC 6797 section 8.1), so it is safe before TLS exists. No `includeSubDomains`
      or `preload`: both commit domains the repository does not know; add them with the
      deployment domain.
    - `/api/` responses add `sandbox` to the CSP (`sandbox_api` in `app.rs`): opened directly in
      a browser, they get an opaque origin and run no script. The UI's `fetch` calls are not
      affected, because the sandbox applies to the response document.
    - `text/html` (`static_files::html_charset`) and `/metrics` carry `charset=utf-8`.
  - The trace span records the matched route template (e.g. `/api/v1/lists/{listId}`), not the
    request path: list IDs act as access secrets and stay out of logs.
  - Accessibility: native form controls; task status as a labeled checkbox; errors linked with
    `aria-describedby`; notices in an `aria-live="polite"` region.
- **Rationale**: one origin, no CORS, no server rendering at runtime (Principle X), small
  runtime (Principle VII).
- **Alternatives considered**: separate static-server container: rejected by the constitution
  stack decision (UI served by the API process).

## R10. "Your lists" in the browser (FR-025 to FR-029)

- **Decision**:
  - Stored in `localStorage` under `tasklists.yourLists.v1` as a JSON array of
    `{ id, title, lastUsedAt }`, most recent first, at most 50 entries.
  - Updated after a successful create (`201`) or a successful load (`200`) of a list.
  - Availability check at start: write and remove a probe key inside `try/catch`. If it fails, or
    stored JSON does not parse or fails validation: hide the section and skip all writes.
  - Never sent to the API.
  - Two tabs: `rememberList` reads the stored array and writes it back in one synchronous
    call, but `localStorage` has no atomic read-modify-write across tabs. If two tabs write in
    the same instant, one entry can be lost. Accepted: the entry is cosmetic and the list stays
    reachable by its URL. No `storage`-event handling.
- **Rationale**: browser-only storage meets FR-028 with no server state and no privacy impact.
- **Alternatives considered**:
  - IndexedDB: rejected; async API and more code for ≤ 50 small records.
  - Cookies: rejected; sent to the server on every request (breaks FR-028's intent).

## R11. Formal model (Principle V)

- **Decision**: one TLA+ module, `formal/Tasklists.tla`, checked by TLC with
  `formal/Tasklists.cfg`.
  - Constants: 2 lists, 2 clients, 4 add-task submissions (idempotency keys), `MaxTasks = 3`,
    `MaxVersion = 3`.
  - Actions: create list; begin an add (take the list lock); commit or fail an add; mark a task
    with the version the client last saw; reload a client's view.
  - Safety invariants (each traced to an FR and a property-based test, see
    [data-model.md](data-model.md#invariants)):
    - `CountMatchesTasks`, `WithinLimit` → FR-016, FR-023
    - `PositionsContiguous` → FR-010
    - `TasksOnlyInExistingLists`, `OneTaskPerKey` → FR-015, FR-012
    - `NoLostUpdate`, `VersionMatchesHistory` → FR-017, FR-018, FR-020
    - `LockHeldByOneAdd` → FR-016
  - Deadlock checking stays on; a client reload is always enabled, so a finished run is not
    reported as a deadlock.
- **Rationale**: the two risky parts of this feature are concurrent adds near the limit and
  stale status changes. Both are covered by the model.
- **Alternatives considered**:
  - Model list creation idempotency too: rejected; it uses the same key mechanism as add-task,
    and adding it multiplies the state space with no new interleavings.
  - Quint or Alloy: rejected by the constitution stack (TLA+ with TLC).

## R12. Runtime configuration (Principle IX)

- **Decision**: one `Config` struct in `api`, loaded from environment variables at start,
  validated, defaults only there. Missing `DATABASE_URL` or any invalid value → exit code 2 with
  a message naming the variable.

  | Variable | Default | Purpose |
  |----------|---------|---------|
  | `DATABASE_URL` | (required) | PostgreSQL connection |
  | `LISTEN_ADDR` | `0.0.0.0:8080` | HTTP listener |
  | `METRICS_ADDR` | `127.0.0.1:9090` | Internal listener for `/metrics`; compose sets `0.0.0.0:9090` (see R13) |
  | `STATIC_DIR` | `/app/ui` | UI build directory |
  | `DB_POOL_MAX` | `10` | Pool size |
  | `DB_ACQUIRE_TIMEOUT_MS` | `2000` | Pool wait before `503` |
  | `DB_STATEMENT_TIMEOUT_MS` | `2000` | Per-statement limit |
  | `REQUEST_TIMEOUT_MS` | `5000` | Whole request limit |
  | `HEADER_READ_TIMEOUT_MS` | `5000` | Time to receive a complete request head; also closes idle keep-alive connections |
  | `REQUEST_BODY_LIMIT_BYTES` | `16384` | Body cap |
  | `SHUTDOWN_GRACE_SECONDS` | `10` | Drain time on `SIGTERM` |
  | `RATE_LIMIT_MAX_CHANGES` | `30` | FR-024 limit |
  | `RATE_LIMIT_WINDOW_SECONDS` | `60` | FR-024 window |
  | `RATE_LIMIT_MAX_CLIENTS` | `10000` | Memory bound |
  | `RATE_LIMIT_CLIENT_IP_HEADER` | (unset) | Trusted client-address header |
  | `IDEMPOTENCY_TTL_HOURS` | `24` | Key retention |
  | `IDEMPOTENCY_SWEEP_INTERVAL_SECONDS` | `600` | Expiry sweep period (R3) |
  | `IDEMPOTENCY_SWEEP_BATCH_SIZE` | `1000` | Rows deleted per sweep batch (R3) |
  | `LOG_LEVEL` | `info` | Log filter |

- **Rationale**: the load tests (SC-002, SC-003) need a different client-address source and the
  rate limit stays a single named value; both are configuration, not code.

## R13. Containers and build (Principles VIII, X)

- **Decision**:
  - `Dockerfile` stages: `ui-build` (Node, `npm ci`, generate, build, precompress) →
    `rust-planner` / `rust-build` (`cargo-chef`, `musl` target, `SQLX_OFFLINE=true`,
    `--locked`) → runtime `gcr.io/distroless/static` (nonroot) with the binary and UI build only.
  - `compose.yaml`: every service runs non-root with a read-only root filesystem, tmpfs `/tmp`,
    `cap_drop: [ALL]`, CPU and memory limits, and an image pinned by digest.
    - `api`: 1 replica, `cpus: 1`, `mem_limit: 128m`.
    - `db`: `postgres:18-alpine` as `user: "70:70"`, `cpus: 1`, `mem_limit: 256m`, tmpfs
      `/var/run/postgresql`, `shared_buffers=32MB`, `max_connections=20`, named volume at
      `/var/lib/postgresql` (PostgreSQL 18 image layout).
  - Metrics: `/metrics` is served on a second listener (`METRICS_ADDR`, default
    `127.0.0.1:9090`, `app::metrics_router`), never on the public listener, which answers `404`
    (ASVS V8.2.1). Compose publishes only port 8080, so the metrics port is reachable only from
    services on the compose network: the k6 container reads `process_resident_memory_bytes`
    through `METRICS_URL`. Who may read it: the metrics scraper and operators on that network.
    The endpoint has no authentication; in a deployment, keep the port off every public
    route, load balancer, and published port. Compose sets `METRICS_ADDR` to
    `0.0.0.0:9090` so other containers can scrape; outside a container the local-only default applies. The endpoint is not in `openapi.yaml`: it is not part of the client API.
  - Database authentication: the `db` service starts with `POSTGRES_INITDB_ARGS=--auth=scram-sha-256`
    and `-c password_encryption=scram-sha-256` (ASVS V11.4.1). `initdb` runs once, so an existing
    `db-data` volume keeps its old `pg_hba.conf`: run `just down-clean` (drops the volume) to apply it.
    The testcontainers PostgreSQL in `crates/*/tests/common` uses the `postgres` module defaults
    (`trust` for the container's own network): it stays as is, because it holds no data.
  - Profiles: `dev` (one-shot `psql` seed loader), `test` and `perf` (set
    `RATE_LIMIT_CLIENT_IP_HEADER`; `perf` adds `k6`), `contract` (Schemathesis), `tlc` (TLA+
    checker). Profile services follow the same rules, each with its own CPU and memory limit.
  - Migrations embedded with `sqlx::migrate!` and run at start under the SQLx migration lock.
  - Health: `api` image has no shell, so the compose health check calls the binary itself
    (`/app/tasklists healthcheck`), which requests `/health/ready` on localhost.
- **Rationale**: matches the constitution budgets (≤ 25 MB image, ≤ 30 MiB idle RSS).

## R14. Testing map (Principle III)

- **Decision**:

  | Level | Tool | Covers |
  |-------|------|--------|
  | Domain unit + property | `cargo-nextest`, `proptest` | Title rules, limits, status transitions, invariants I1–I9 |
  | Features | in-memory repository fakes | Each use case's outcomes and errors |
  | Repository integration | `testcontainers` (PostgreSQL 18) | Locking, limit race, idempotency, compare-and-set, timeouts |
  | API contract | Schemathesis vs running container | `openapi.yaml` conformance |
  | API integration | `reqwest` vs running container | Rate limit (SC-008), idempotency replay, 412/428 |
  | UI component | Vitest + Testing Library | Forms, counters, notices, "Your lists" storage rules |
  | E2E | Playwright + `axe-core` vs `compose.yaml` | Every acceptance scenario, named `us<N>_<scenario>` |
  | Pseudo-locale | Playwright with `?lang=en-XA` | No untranslated text |
  | Load | k6 (`perf` profile) | SC-002, SC-003, Principle VII budgets |
  | Model | TLC | `formal/Tasklists.tla` invariants |
  | Address guessing | Rust integration test | SC-007 (1,000,000 random UUIDs vs 10,000 lists) |

- **Walkthroughs**: SC-006 and SC-009 are manual usability checks, recorded in the feature
  folder; not CI gates.
