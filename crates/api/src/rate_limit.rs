//! Per-client sliding-window rate limit on writes (FR-024, SC-008; research R5).
//!
//! Each client keeps the timestamps of its last `max_changes` accepted writes. A write is
//! accepted while fewer than `max_changes` fall inside the last `window`. Memory is bounded:
//! at most `max_clients` clients; idle clients are swept once per window, and when the table is
//! still full the least recently active client is evicted. Time comes from the injected
//! [`Clock`], so tests drive it without sleeps.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use domain::Timestamp;
use domain::ports::Clock;
use serde_json::Value;

use crate::app::AppState;
use crate::problem::Problem;
use crate::problem_types;

/// Limiter settings (from `Config`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitSettings {
    /// Most accepted writes per client per window (`RATE_LIMIT_MAX_CHANGES`).
    pub max_changes: usize,
    /// Window length (`RATE_LIMIT_WINDOW_SECONDS`).
    pub window: Duration,
    /// Most tracked clients (`RATE_LIMIT_MAX_CLIENTS`).
    pub max_clients: usize,
}

/// Whether a write may proceed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allowed,
    /// Rejected; the oldest counted write leaves the window in this many seconds (≥ 1).
    Limited {
        retry_after_seconds: u64,
    },
}

#[derive(Debug, Default)]
struct LimiterState {
    clients: HashMap<String, VecDeque<Timestamp>>,
    last_sweep: Option<Timestamp>,
}

/// In-process sliding-window log, shared by all requests (one API replica, research R5).
pub struct RateLimiter {
    settings: RateLimitSettings,
    window: time::Duration,
    clock: Arc<dyn Clock>,
    state: Mutex<LimiterState>,
}

impl std::fmt::Debug for RateLimiter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RateLimiter")
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

impl RateLimiter {
    #[must_use]
    pub fn new(settings: RateLimitSettings, clock: Arc<dyn Clock>) -> Self {
        let window = time::Duration::try_from(settings.window).unwrap_or(time::Duration::MAX);
        Self {
            settings,
            window,
            clock,
            state: Mutex::new(LimiterState::default()),
        }
    }

    /// Counts a write by `client` if allowed.
    pub fn check(&self, client: &str) -> Decision {
        let now = self.clock.now();
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        self.sweep_if_due(&mut state, now);
        if !state.clients.contains_key(client) {
            self.make_room(&mut state, now);
        }
        let stamps = state.clients.entry(client.to_owned()).or_default();
        while stamps
            .front()
            .is_some_and(|oldest| !self.in_window(*oldest, now))
        {
            stamps.pop_front();
        }
        if stamps.len() < self.settings.max_changes {
            stamps.push_back(now);
            return Decision::Allowed;
        }
        let oldest = stamps.front().copied().unwrap_or(now);
        let leaves_at = oldest.checked_add(self.window).unwrap_or(now);
        Decision::Limited {
            retry_after_seconds: ceil_seconds(leaves_at.duration_since(now)),
        }
    }

    /// Number of tracked clients.
    pub fn client_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clients
            .len()
    }

    /// Whether `client` is tracked.
    pub fn tracks(&self, client: &str) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clients
            .contains_key(client)
    }

    fn in_window(&self, stamp: Timestamp, now: Timestamp) -> bool {
        stamp
            .checked_add(self.window)
            .is_none_or(|leaves| leaves > now)
    }

    fn sweep_if_due(&self, state: &mut LimiterState, now: Timestamp) {
        let due = state
            .last_sweep
            .is_none_or(|last| now.duration_since(last) >= self.window);
        if due {
            self.sweep(state, now);
        }
    }

    /// Drops clients with no write inside the window.
    fn sweep(&self, state: &mut LimiterState, now: Timestamp) {
        state
            .clients
            .retain(|_, stamps| stamps.back().is_some_and(|last| self.in_window(*last, now)));
        state.last_sweep = Some(now);
    }

    /// Frees a slot for a new client: sweep, then evict the least recently active.
    fn make_room(&self, state: &mut LimiterState, now: Timestamp) {
        if state.clients.len() < self.settings.max_clients {
            return;
        }
        self.sweep(state, now);
        while state.clients.len() >= self.settings.max_clients {
            let least_recent = state
                .clients
                .iter()
                .min_by_key(|(_, stamps)| stamps.back().copied())
                .map(|(client, _)| client.clone());
            match least_recent {
                Some(client) => state.clients.remove(&client),
                None => break,
            };
        }
    }
}

fn ceil_seconds(duration: time::Duration) -> u64 {
    let whole = duration.whole_seconds();
    let rounded = if duration.subsec_nanoseconds() > 0 {
        whole + 1
    } else {
        whole
    };
    u64::try_from(rounded).unwrap_or(0).max(1)
}

/// The client's network address (research R5): when the trusted header is configured, its
/// last entry, the one the proxy appended, if it is an IP address; otherwise the socket peer.
/// Entries to the left come from the client and are ignored.
fn client_address(request: &Request, header: Option<&str>) -> String {
    if let Some(address) = header
        .and_then(|name| request.headers().get_all(name).iter().next_back())
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.rsplit(',').next())
        .and_then(|last| last.trim().parse::<IpAddr>().ok())
    {
        return address.to_string();
    }
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or_else(String::new, |ConnectInfo(peer)| peer.ip().to_string())
}

/// Middleware: limits `POST` and `PUT`; reads are never limited.
pub async fn middleware(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if request.method() != Method::POST && request.method() != Method::PUT {
        return next.run(request).await;
    }
    let client = client_address(
        &request,
        state.config.rate_limit_client_ip_header.as_deref(),
    );
    match state.limiter.check(&client) {
        Decision::Allowed => next.run(request).await,
        Decision::Limited {
            retry_after_seconds,
        } => Problem::new(&problem_types::RATE_LIMITED)
            .with_extension("retryAfterSeconds", Value::from(retry_after_seconds))
            .with_retry_after(retry_after_seconds)
            .into_response(),
    }
}
