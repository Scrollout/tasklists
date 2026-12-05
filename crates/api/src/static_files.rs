//! Serves the prebuilt UI (research R9): precompressed Brotli and gzip files, `index.html` for
//! unknown non-API paths, and cache headers by path.

use std::path::Path;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use tower_http::services::{ServeDir, ServeFile};

/// Route of content-hashed build assets, relative to the static directory.
pub const IMMUTABLE_ROUTE: &str = "/_app/immutable";
/// Path prefix of content-hashed build assets.
const IMMUTABLE_PREFIX: &str = "/_app/immutable/";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_CACHE: &str = "no-cache";
/// Longest file name the file system accepts (`NAME_MAX`).
const MAX_SEGMENT_BYTES: usize = 255;
/// Longest path the file system accepts (`PATH_MAX`).
const MAX_PATH_BYTES: usize = 4096;

/// The static file service with SPA fallback to `index.html`.
pub fn service(static_dir: &Path) -> Router {
    let index = ServeFile::new(static_dir.join("index.html"))
        .precompressed_br()
        .precompressed_gzip();
    let files = ServeDir::new(static_dir)
        .precompressed_br()
        .precompressed_gzip()
        .append_index_html_on_directories(true)
        .fallback(index);
    Router::new()
        .fallback_service(files)
        .layer(from_fn(spa_guard))
}

/// The content-hashed assets, without the SPA fallback: a missing hash (e.g. a stale page after a
/// redeploy) is `404`, never `index.html` cached as immutable.
pub fn immutable_service(static_dir: &Path) -> Router {
    let files = ServeDir::new(static_dir.join(IMMUTABLE_ROUTE.trim_start_matches('/')))
        .precompressed_br()
        .precompressed_gzip();
    Router::new()
        .fallback_service(files)
        .layer(from_fn(immutable_guard))
}

/// Whether the file system would reject `path` instead of reporting "not found": a NUL byte, a
/// segment over `NAME_MAX`, or a path over `PATH_MAX`. `ServeDir` answers `500` for these.
fn unreadable(path: &str) -> bool {
    path.len() >= MAX_PATH_BYTES
        || path.split('/').any(|segment| {
            let decoded = percent_decode(segment);
            decoded.len() > MAX_SEGMENT_BYTES || decoded.contains(&0)
        })
}

fn percent_decode(segment: &str) -> Vec<u8> {
    let bytes = segment.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = bytes
            .get(index + 1..index + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[index], hex) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    decoded
}

/// Both services pick a precompressed file by `Accept-Encoding`, so caches must key on it.
fn vary_on_encoding(response: &mut Response) {
    response
        .headers_mut()
        .append(header::VARY, HeaderValue::from_static("accept-encoding"));
}

/// An unreadable path is not found: serve the SPA fallback (research R9).
async fn spa_guard(mut request: Request, next: Next) -> Response {
    if unreadable(request.uri().path()) {
        *request.uri_mut() = Uri::from_static("/");
    }
    let mut response = next.run(request).await;
    vary_on_encoding(&mut response);
    response
}

/// An unreadable hashed-asset path is a missing asset: `404`, never `index.html`.
async fn immutable_guard(request: Request, next: Next) -> Response {
    let mut response = if unreadable(request.uri().path()) {
        StatusCode::NOT_FOUND.into_response()
    } else {
        next.run(request).await
    };
    vary_on_encoding(&mut response);
    response
}

/// Middleware: hashed assets are cached for a year; everything else is revalidated.
pub async fn cache_control(request: Request, next: Next) -> Response {
    let immutable = request.uri().path().starts_with(IMMUTABLE_PREFIX);
    let mut response = next.run(request).await;
    if response.status().is_success() && !response.headers().contains_key(header::CACHE_CONTROL) {
        let value = if immutable { IMMUTABLE } else { NO_CACHE };
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    }
    response
}

/// Middleware: `text/html` carries `charset=utf-8`, so no client guesses the encoding
/// (ASVS V4.1.1). `ServeDir` and `ServeFile` send the bare media type.
pub async fn html_charset(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let bare_html = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"text/html"));
    if bare_html {
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=utf-8"),
        );
    }
    response
}
