//! Composition root: application state and the router with its middleware stack.

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::Response;
use axum::routing::{any, get, post, put};
use domain::ports::{Clock, ListIdGenerator, TaskIdGenerator};
use repository::{Database, PgTaskListRepository};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::rate_limit::RateLimiter;
use crate::routes::{self, health, lists, tasks};
use crate::system::{RandomListIds, SystemClock, TimeOrderedTaskIds};
use crate::{problem, rate_limit, static_files, telemetry};

/// Content Security Policy header. Script and style rules come from the UI's build-time
/// `<meta>` policy with hashes (`SvelteKit` `kit.csp`, research R9); this header adds the
/// directives a `<meta>` policy cannot carry.
const CONTENT_SECURITY_POLICY: &str =
    "base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'";
/// List addresses are access secrets (FR-022): never send them as a referrer.
const REFERRER_POLICY: &str = "no-referrer";

/// Browsers use HTTPS only for a year after the first HTTPS response (ASVS V3.4.1). Over plain
/// HTTP browsers ignore the header (RFC 6797 section 8.1). No `includeSubDomains` and no
/// `preload`: both commit domains this repository does not know.
const STRICT_TRANSPORT_SECURITY: &str = "max-age=31536000";
/// Added to the policy of `/api/` responses: opened directly, they run no script and get an
/// opaque origin (ASVS V3.2.1). The UI's `fetch` calls are not affected: the sandbox applies to
/// the response document, not to the page that requested it.
const API_SANDBOX: &str = "sandbox";
/// Path prefix of every API response.
const API_PREFIX: &str = "/api";
/// Served only by the internal metrics listener; the public router reserves it as `404`.
pub const METRICS_PATH: &str = "/metrics";

/// Shared state of every handler.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: Database,
    pub task_lists: PgTaskListRepository,
    pub clock: Arc<dyn Clock>,
    pub list_ids: Arc<dyn ListIdGenerator>,
    pub task_ids: Arc<dyn TaskIdGenerator>,
    pub limiter: Arc<RateLimiter>,
}

impl AppState {
    /// Production state: system clock, OS-random list IDs, UUIDv7 task IDs.
    #[must_use]
    pub fn new(config: Config, db: Database) -> Self {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let limiter = Arc::new(RateLimiter::new(
            config.rate_limit_settings(),
            clock.clone(),
        ));
        Self {
            task_lists: db.task_lists(),
            db,
            clock,
            list_ids: Arc::new(RandomListIds),
            task_ids: Arc::new(TimeOrderedTaskIds),
            limiter,
            config: Arc::new(config),
        }
    }

    /// Replaces the clock (also used by the rate limiter).
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.limiter = Arc::new(RateLimiter::new(
            self.config.rate_limit_settings(),
            clock.clone(),
        ));
        self.clock = clock;
        self
    }

    /// Replaces the ID generators.
    #[must_use]
    pub fn with_id_generators(
        mut self,
        list_ids: Arc<dyn ListIdGenerator>,
        task_ids: Arc<dyn TaskIdGenerator>,
    ) -> Self {
        self.list_ids = list_ids;
        self.task_ids = task_ids;
        self
    }
}

/// Router of the internal metrics listener: `GET /metrics` only. Never bind it to a published
/// address (ASVS V8.2.1, research R6).
pub fn metrics_router() -> Router {
    Router::new().route(METRICS_PATH, get(telemetry::metrics_endpoint))
}

/// Appends `sandbox` to the Content Security Policy of `/api/` responses.
async fn sandbox_api(request: Request, next: Next) -> Response {
    let api = {
        let path = request.uri().path();
        path == API_PREFIX || path.starts_with("/api/")
    };
    let mut response = next.run(request).await;
    if api {
        let policy = response
            .headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .and_then(|value| value.to_str().ok())
            .map_or_else(
                || API_SANDBOX.to_owned(),
                |existing| format!("{existing}; {API_SANDBOX}"),
            );
        if let Ok(value) = HeaderValue::from_str(&policy) {
            response
                .headers_mut()
                .insert(header::CONTENT_SECURITY_POLICY, value);
        }
    }
    response
}

/// The router. Middleware, outermost first: security headers → request ID → trace
/// → metrics → problem bodies → timeout → body limit (`413`) → cache headers → routes. Metrics sit
/// outside the timeout and body limit, so `408` and `413` are counted. Security headers come first
/// so every response carries them, including `413` and `408` from inner layers.
pub fn router(state: AppState) -> Router {
    let config = state.config.clone();
    let api = Router::new()
        .route("/lists", post(lists::create))
        .route("/lists/{listId}", get(lists::get))
        .route("/lists/{listId}/tasks", post(tasks::add))
        .route(
            "/lists/{listId}/tasks/{taskId}/status",
            put(tasks::set_status),
        )
        .fallback(routes::not_found)
        .method_not_allowed_fallback(routes::method_not_allowed)
        .layer(from_fn_with_state(state.clone(), rate_limit::middleware));

    // `Router::layer` wraps outward: the last layer added runs first.
    Router::new()
        .nest("/api/v1", api)
        .route("/api", any(routes::not_found))
        .route("/api/{*rest}", any(routes::not_found))
        // Reserved, so the SPA fallback never answers it on the public port (ASVS V8.2.1).
        .route(METRICS_PATH, any(routes::not_found))
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready))
        .nest_service(
            static_files::IMMUTABLE_ROUTE,
            static_files::immutable_service(&config.static_dir),
        )
        .fallback_service(static_files::service(&config.static_dir))
        .layer(from_fn(static_files::cache_control))
        .layer(from_fn(static_files::html_charset))
        .layer(RequestBodyLimitLayer::new(config.request_body_limit_bytes))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            config.request_timeout,
        ))
        .layer(from_fn(problem::middleware_problems))
        .layer(from_fn(telemetry::record_metrics))
        .layer(TraceLayer::new_for_http().make_span_with(telemetry::request_span))
        .layer(PropagateRequestIdLayer::new(HeaderName::from_static(
            telemetry::REQUEST_ID_HEADER,
        )))
        .layer(SetRequestIdLayer::new(
            HeaderName::from_static(telemetry::REQUEST_ID_HEADER),
            MakeRequestUuid,
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static(REFERRER_POLICY),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CONTENT_SECURITY_POLICY),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static(STRICT_TRANSPORT_SECURITY),
        ))
        .layer(from_fn(sandbox_api))
        .with_state(state)
}
