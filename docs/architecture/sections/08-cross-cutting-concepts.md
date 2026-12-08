---
type: arc42 Section
title: 08 Cross-cutting Concepts
description: The rules that apply across building blocks, each with the source that sets it.
tags: ["08"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:47:48Z" }
sources:
  - id: constitution-v
    resource: ../../../.specify/memory/constitution.md#v-formally-verified-domain
    title: Constitution, Principle V
  - id: constitution-vi
    resource: ../../../.specify/memory/constitution.md#vi-contract-first-api
    title: Constitution, Principle VI
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: constitution-ix
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
  - id: constitution-xi
    resource: ../../../.specify/memory/constitution.md#xi-proved-domain-code
    title: Constitution, Principle XI
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: spec-006
    resource: ../../../specs/006-arc42-okf-docs/spec.md
    title: Spec 006, FR-004
  - id: problem-types
    resource: ../../../crates/api/src/problem_types.rs
    title: crates/api/src/problem_types.rs
  - id: telemetry
    resource: ../../../crates/api/src/telemetry.rs
    title: crates/api/src/telemetry.rs
  - id: messages
    resource: ../../../ui/messages/en.json
    title: ui/messages/en.json
  - id: formal
    resource: ../../../formal
    title: formal/
  - id: proofs
    resource: ../../../proofs
    title: proofs/
---

Each rule below applies to more than one building block. See the [building block view](05-building-block-view.md) for the blocks.

# Errors

- The API returns errors as RFC 9457 Problem Details (`application/problem+json`) with stable `type` URIs.[^constitution-vi]
- One constants module in `api` defines every problem `type` URI. The OpenAPI document describes them.[^constitution-ix] [^problem-types]

# Concurrency

- Updates use optimistic concurrency: `ETag` on reads, `If-Match` on writes.[^constitution-vi]
- A stale version and a missing `If-Match` each get the status code that [Principle VI](../principles/vi-contract-first-api.md) defines.[^constitution-vi]

# Idempotency

- `PUT` and `DELETE` are idempotent. `POST` create accepts an `Idempotency-Key` header.[^constitution-vi]

# Logs

- Logs are structured JSON on stdout and carry a request ID for each request.[^constitution-viii] [^telemetry]

# Metrics

- The API exposes Prometheus metrics: request rate, errors, latency, and resident memory.[^constitution-viii] [^telemetry]

# Health

- The API exposes `/health/live` and `/health/ready`. Readiness checks the database.[^constitution-viii]
- The API shuts down gracefully on `SIGTERM` and drains in-flight requests.[^constitution-viii]
- The nodes that run these endpoints: [deployment view](07-deployment-view.md).

# Single source of truth

- Each value, name, query, and text lives in exactly one place.[^constitution-ix]
- Business limits are named domain constants. The OpenAPI document states the same value, and a test asserts that they match.[^constitution-ix]
- Runtime configuration loads once at startup into one typed `Config` struct. Defaults live only there.[^constitution-ix]
- UI text lives in a message catalog.[^constitution-ix] [^messages]
- This architecture documentation links to a value instead of copying it.[^spec-006]

# Security

- The project meets the OWASP ASVS level that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) name, limits request body size, and sets security headers.[^constitution-standards]
- Secrets never appear in the repository. `gitleaks` runs in `just lint` and in the pre-commit hook.[^constitution-ix]
- Containers run non-root, with a read-only root filesystem and no capabilities.[^constitution-viii]

# Accessibility

- The UI meets the WCAG level that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) name. Playwright E2E tests run `axe-core`, and the Standards set the result they must reach.[^constitution-standards]

# Time

- Timestamps are stored in UTC (`timestamptz`) and rendered in the locale of the user.[^constitution-standards]

# IDs

- The domain generates IDs through an injected generator. The default is UUIDv7.[^constitution-standards]
- An ID that acts as an access secret uses UUIDv4 from the OS random source.[^constitution-standards]

# Formal models

- TLA+ models live in `formal/`. Each module has a TLC config of the same base name.[^constitution-v] [^formal]
- There is one model for each domain. Each invariant traces to a requirement and to a property-based test.[^constitution-v]

# Proofs

- Domain rules carry Verus `requires` and `ensures` statements. Each statement must be shown to reject at least one planted bug before its task is done.[^constitution-xi]
- What the proofs assume and do not prove is listed in `proofs/`.[^proofs]

# Cross-cutting concept files

Each cross-cutting concept has its own concept file:

- [Accessibility](../cross-cutting/accessibility.md) - The UI meets a WCAG level, and Playwright E2E tests check it with axe-core.
- [Code Proofs](../cross-cutting/code-proofs.md) - Verus proves the domain rules, each proof rejects a planted bug, and a list names what the proofs do not cover.
- [Error Responses](../cross-cutting/error-responses.md) - Every API error is an RFC 9457 Problem Details document with a stable type URI.
- [Formal Models](../cross-cutting/formal-models.md) - TLA+ models of the domain are checked with TLC, and each invariant traces to a requirement.
- [Health Checks and Shutdown](../cross-cutting/health-checks.md) - The API reports liveness and readiness and shuts down gracefully on SIGTERM.
- [Idempotency](../cross-cutting/idempotency.md) - Repeated writes have the effect of one write, and create requests carry an Idempotency-Key.
- [Identifiers](../cross-cutting/identifiers.md) - The domain generates IDs through an injected generator, with UUIDv7 by default and UUIDv4 for access secrets.
- [Metrics](../cross-cutting/metrics.md) - The API exposes Prometheus metrics for request rate, errors, latency, and resident memory.
- [Optimistic Concurrency](../cross-cutting/optimistic-concurrency.md) - Reads return an ETag and writes need an If-Match header, so a stale write is rejected.
- [Security](../cross-cutting/security.md) - The project meets an OWASP ASVS level, limits request bodies, sets security headers, and keeps secrets out of the repository.
- [Single Source of Truth](../cross-cutting/single-source-of-truth.md) - Each value, name, query, and text is defined in exactly one place.
- [Structured Logs](../cross-cutting/structured-logs.md) - The API writes structured JSON logs to stdout and tags each request with a request ID.
- [Time](../cross-cutting/time.md) - Timestamps are stored in UTC and rendered in the locale of the user.
- [UI Text](../cross-cutting/ui-text.md) - UI text lives in a message catalog, and a pseudo-locale run finds untranslated text.

[^constitution-v]: Constitution, Principle V

[^spec-006]: Spec 006, FR-004

[^constitution-vi]: Constitution, Principle VI

[^constitution-viii]: Constitution, Principle VIII

[^constitution-ix]: Constitution, Principle IX

[^constitution-xi]: Constitution, Principle XI

[^constitution-standards]: Constitution, Technology Stack and Engineering Standards

[^problem-types]: crates/api/src/problem_types.rs

[^telemetry]: crates/api/src/telemetry.rs

[^messages]: ui/messages/en.json

[^formal]: formal/

[^proofs]: proofs/
