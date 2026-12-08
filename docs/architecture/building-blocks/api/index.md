# Building Block

* [api::app](app.md) - Composition root of the API with the shared application state, the router, and the middleware stack.
* [api::config](config.md) - Typed and validated runtime configuration that the API loads once at start from environment variables.
* [api::dto](dto.md) - JSON shapes of the API and the encoders that build the responses stored with idempotency keys.
* [api::extract](extract.md) - Request extractors for write requests, covering the idempotency key, the version precondition, the JSON body, and the request fingerprint.
* [api::problem](problem.md) - RFC 9457 problem details built as problem JSON responses, with a middleware for bodies that other layers produce.
* [api::problem_types](problem_types.md) - The single source of every problem type identifier, with its title and HTTP status.
* [api::rate_limit](rate_limit.md) - Per-client sliding-window rate limit on write requests, with bounded memory and an injected clock.
* [api::routes](routes.md) - HTTP handlers that map requests to feature commands and feature results to responses.
* [api::server](server.md) - Process lifecycle of the API, covering start-up, serving with a header-read timeout, the sweep task, and graceful shutdown.
* [api::static_files](static_files.md) - Serves the prebuilt UI with precompressed files, a single-page-app fallback, path guards, and cache headers by path.
* [api::system](system.md) - Production implementations of the domain clock and ID generator ports.
* [api::telemetry](telemetry.md) - Structured JSON logs with a request ID per request and Prometheus metrics for request rate, errors, latency, and memory.
