# Building Block

* [api::app](app.md) - Composition root of the API with its state, router, and middleware.
* [api::config](config.md) - Typed and validated runtime configuration that the API loads once at start from environment variables.
* [api::dto](dto.md) - JSON shapes of the API and the encoders for stored responses.
* [api::extract](extract.md) - Request extractors for the idempotency key, version, body, and fingerprint.
* [api::problem](problem.md) - RFC 9457 problem details built as problem JSON responses.
* [api::problem_types](problem_types.md) - The single source of every problem type identifier, with its title and HTTP status.
* [api::rate_limit](rate_limit.md) - Per-client sliding-window rate limit on write requests, with bounded memory and an injected clock.
* [api::routes](routes.md) - HTTP handlers that map requests to feature commands and feature results to responses.
* [api::server](server.md) - Process lifecycle of the API, from start-up to graceful shutdown.
* [api::static_files](static_files.md) - The API serves the prebuilt UI with a single-page-app fallback.
* [api::system](system.md) - Production implementations of the domain clock and ID generator ports.
* [api::telemetry](telemetry.md) - Structured JSON logs with a request ID and Prometheus metrics.
