# Cross-cutting Concept

* [Accessibility](accessibility.md) - The UI meets a WCAG level, and Playwright E2E tests check it with axe-core.
* [Code Proofs](code-proofs.md) - Verus proves the domain rules, and each proof rejects a planted bug.
* [Error Responses](error-responses.md) - Every API error is an RFC 9457 Problem Details document with a stable type URI.
* [Formal Models](formal-models.md) - TLA+ models of the domain are checked with TLC.
* [Health Checks and Shutdown](health-checks.md) - The API reports liveness and readiness and shuts down gracefully on SIGTERM.
* [Idempotency](idempotency.md) - Repeated writes have the effect of one write, and create requests carry an Idempotency-Key.
* [Identifiers](identifiers.md) - The domain generates IDs through an injected generator, UUIDv7 by default.
* [Metrics](metrics.md) - The API exposes Prometheus metrics for request rate, errors, latency, and resident memory.
* [Optimistic Concurrency](optimistic-concurrency.md) - Reads return an ETag and writes need an If-Match header.
* [Security](security.md) - The project meets an OWASP ASVS level and keeps secrets out of the repository.
* [Single Source of Truth](single-source-of-truth.md) - Each value, name, query, and text is defined in exactly one place.
* [Structured Logs](structured-logs.md) - The API writes structured JSON logs to stdout with a request ID.
* [Time](time.md) - Timestamps are stored in UTC and rendered in the locale of the user.
* [UI Text](ui-text.md) - UI text lives in a message catalog, and a pseudo-locale run finds untranslated text.
