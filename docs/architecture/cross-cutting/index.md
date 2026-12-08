# Cross-cutting Concept

* [Accessibility](accessibility.md) - The UI meets a WCAG level, and Playwright E2E tests check it with axe-core.
* [Code Proofs](code-proofs.md) - Verus proves the domain rules, each proof rejects a planted bug, and a list names what the proofs do not cover.
* [Error Responses](error-responses.md) - Every API error is an RFC 9457 Problem Details document with a stable type URI.
* [Formal Models](formal-models.md) - TLA+ models of the domain are checked with TLC, and each invariant traces to a requirement.
* [Health Checks and Shutdown](health-checks.md) - The API reports liveness and readiness and shuts down gracefully on SIGTERM.
* [Idempotency](idempotency.md) - Repeated writes have the effect of one write, and create requests carry an Idempotency-Key.
* [Identifiers](identifiers.md) - The domain generates IDs through an injected generator, with UUIDv7 by default and UUIDv4 for access secrets.
* [Metrics](metrics.md) - The API exposes Prometheus metrics for request rate, errors, latency, and resident memory.
* [Optimistic Concurrency](optimistic-concurrency.md) - Reads return an ETag and writes need an If-Match header, so a stale write is rejected.
* [Security](security.md) - The project meets an OWASP ASVS level, limits request bodies, sets security headers, and keeps secrets out of the repository.
* [Single Source of Truth](single-source-of-truth.md) - Each value, name, query, and text is defined in exactly one place.
* [Structured Logs](structured-logs.md) - The API writes structured JSON logs to stdout and tags each request with a request ID.
* [Time](time.md) - Timestamps are stored in UTC and rendered in the locale of the user.
* [UI Text](ui-text.md) - UI text lives in a message catalog, and a pseudo-locale run finds untranslated text.
