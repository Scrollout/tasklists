# Quickstart: Tasklists Tracer

**Feature**: `001-tasklists-tracer` | **Date**: 2026-12-05 | **Plan**: [plan.md](plan.md)

Run guide that proves the feature works end to end.
Commands refer to `just` recipes and `compose.yaml` profiles created during implementation
(see [plan.md](plan.md#project-structure)).

## Prerequisites

- Docker 24+ or Podman 5+ with Compose and BuildKit
- `just`
- For local development outside containers: the Rust toolchain from `rust-toolchain.toml` and
  the Node version from `ui/package.json` `engines`
- After cloning: `lefthook install`

No other tools are needed: linters, TLC, Schemathesis, Playwright, and k6 run in containers.

## 1. Build and start

```bash
just build        # docker compose build: compiles API and UI inside the image (Principle X)
just up           # docker compose up -d api db; waits for /health/ready
```

Expected:

- `curl -fsS localhost:8080/health/ready` → `{"status":"ok"}`
- `curl -s -o /dev/null -w '%{http_code}' localhost:8080/metrics` → `404` (metrics are on the
  internal listener, port 9090, which compose does not publish; compose sets `METRICS_ADDR` to
  `0.0.0.0:9090` in the container, the binary alone defaults to `127.0.0.1:9090`; scrape it from
  a service on the compose network, e.g. `docker compose exec db wget -qO- http://api:9090/metrics`)
- `docker image ls tasklists-api` → size ≤ 25 MB
- `docker stats --no-stream tasklists-api` → memory ≤ 30 MiB while idle

## 2. P1 tracer by hand (US1)

1. Open `http://localhost:8080/`.
2. Create the list "Groceries".
   → The address changes to `/lists/<uuid>`; the page shows "Groceries" and the empty-list
   message.
3. Add the task "Buy milk".
   → It appears at the end of the list as open; the task field is cleared.
4. Reload the page.
   → "Groceries" and "Buy milk" are still shown.

Same journey through the API:

```bash
LIST=$(curl -fsS -X POST localhost:8080/api/v1/lists \
  -H 'Content-Type: application/json' -H "Idempotency-Key: $(uuidgen)" \
  -d '{"title":"Groceries"}' | jq -r .id)
curl -fsS -X POST "localhost:8080/api/v1/lists/$LIST/tasks" \
  -H 'Content-Type: application/json' -H "Idempotency-Key: $(uuidgen)" \
  -d '{"title":"Buy milk"}'
curl -fsS "localhost:8080/api/v1/lists/$LIST" | jq '.tasks[] | {title, status, version}'
```

Expected: one task, `"status": "open"`, `"version": 1`.
Response shapes: [contracts/openapi.yaml](contracts/openapi.yaml).

## 3. Failure checks (US1)

| Check | How | Expected |
|-------|-----|----------|
| Empty title | Submit "   " as a task | `422`, `validation-failed`, code `required`; text kept |
| Too long | Submit 201 characters | `422`, code `too-long`, `limit: 200`; text kept |
| Unknown list | Open `/lists/<random uuid>` | List-not-found message with a link to create a list |
| Duplicate submission | Send the same `POST` twice with one `Idempotency-Key` | Same `201` body twice; one task stored |
| Saving fails | `docker compose stop db`, then add a task | `503`, `storage-unavailable`; text kept; "Try again" offered |
| Loading fails | With `db` stopped, reload a list page | Loading-failed message with retry; list not shown as empty |
| Full list | Add a task to a list with 100 tasks | `409`, `list-full`; text kept |
| Rate limit | Send 31 writes within 60 s from one address | 31st → `429`, `Retry-After`, `retryAfterSeconds` |

Restart the database after the failure checks: `docker compose start db`.

## 4. P2 and P3 by hand

- **US2**: mark "Buy milk" done → shown as done; reload → still done; mark open → open.
  Open the same list in a second browser, change the task in one, then change it in the other
  without reloading → the second shows the current status and the "changed by another user"
  notice.
- **US3**: close the tab, open `http://localhost:8080/` → "Your lists" shows "Groceries".
  Open the home page in a private window → no "Your lists" section.

## 5. Automated validation

```bash
just lint         # CI gate 1: format, lint, SQL location, gitleaks, sqlx metadata
just test         # unit, property, use-case tests; coverage and mutation thresholds
just tlc          # TLC on specs/001-tasklists-tracer/formal/Tasklists.tla
just test-repo    # repository integration tests against PostgreSQL 18 (testcontainers)
just image-check  # Trivy, image size, container-structure-test
just contract     # Schemathesis against the running API
just e2e          # Playwright + axe-core on compose.yaml, every acceptance scenario
just e2e-pseudo   # Playwright with ?lang=en-XA: no untranslated text
just perf         # k6 (perf profile): SC-002, SC-003, Principle VII budgets
```

Expected: every command exits `0`.

| Command | Proves |
|---------|--------|
| `just tlc` | Invariants I1–I8 hold ([data-model.md](data-model.md#invariants)); about 236,000 distinct states, no violations |
| `just e2e` | US1 scenarios 1–24, US2 scenarios 1–6, US3 scenarios 1–6; tests named `us<N>_<scenario>` |
| `just test-repo` | Limit race (US1-22), concurrent adds (US1-18), stale changes (US2-4, US2-5), SC-007 |
| `just perf` | SC-002 (95% of adds ≤ 1 s), SC-003 (50 concurrent adds → 50 tasks), p95 ≤ 25 ms at 500 req/s |

## 6. Manual walkthroughs

SC-006 and SC-009 need 5 first-time users each.
Record results in `specs/001-tasklists-tracer/walkthroughs.md`: date, participant count,
successes, and observed problems.

## 7. Stop

```bash
just down         # docker compose down (keeps the database volume)
just down-clean   # also removes the database volume
```
