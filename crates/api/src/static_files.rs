//! Serves the prebuilt UI (research R9): precompressed Brotli and gzip files, `index.html` for
//! unknown non-API paths, and cache headers by path.

use std::path::Path;

use axum::extract::Request;
use axum::http::{HeaderValue, header};
use axum::middleware::Next;
use axum::response::Response;
use tower_http::services::{ServeDir, ServeFile};

/// Route of content-hashed build assets, relative to the static directory.
pub const IMMUTABLE_ROUTE: &str = "/_app/immutable";
/// Path prefix of content-hashed build assets.
const IMMUTABLE_PREFIX: &str = "/_app/immutable/";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_CACHE: &str = "no-cache";

/// The static file service with SPA fallback to `index.html`.
#[must_use]
pub fn service(static_dir: &Path) -> ServeDir<ServeFile> {
    let index = ServeFile::new(static_dir.join("index.html"))
        .precompressed_br()
        .precompressed_gzip();
    ServeDir::new(static_dir)
        .precompressed_br()
        .precompressed_gzip()
        .append_index_html_on_directories(true)
        .fallback(index)
}

/// The content-hashed assets, without the SPA fallback: a missing hash (e.g. a stale page after a
/// redeploy) is `404`, never `index.html` cached as immutable.
#[must_use]
pub fn immutable_service(static_dir: &Path) -> ServeDir {
    ServeDir::new(static_dir.join(IMMUTABLE_ROUTE.trim_start_matches('/')))
        .precompressed_br()
        .precompressed_gzip()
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
