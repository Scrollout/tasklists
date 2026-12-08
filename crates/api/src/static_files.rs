//! Serves the prebuilt UI (research R9): precompressed Brotli and gzip files, `index.html` for
//! unknown non-API paths, and cache headers by path.

use std::path::Path;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use tower_http::services::{ServeDir, ServeFile};
#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;

/// Route of content-hashed build assets, relative to the static directory.
pub const IMMUTABLE_ROUTE: &str = "/_app/immutable";
/// Path prefix of content-hashed build assets.
const IMMUTABLE_PREFIX: &str = "/_app/immutable/";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_CACHE: &str = "no-cache";
/// Longest file name the file system accepts (`NAME_MAX`).
#[cfg_attr(verus_only, verus_verify)]
const MAX_SEGMENT_BYTES: usize = 255;
/// Longest path the file system accepts (`PATH_MAX`).
#[cfg_attr(verus_only, verus_verify)]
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
#[cfg_attr(verus_only, verus_verify)]
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        ensures
            r == spec_unreadable(path.spec_bytes()), // 005 FR-002
    )
)]
fn unreadable(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() >= MAX_PATH_BYTES {
        return true;
    }
    // Each pass reads the segment that starts at `start`; a loop keeps stack use constant for any
    // path (005 research R3).
    let mut start = 0;
    #[cfg_attr(verus_only, verus_spec(
        invariant
            bytes@ == path.spec_bytes(),
            bytes@.len() < SPEC_MAX_PATH_BYTES,
            start <= bytes@.len(),
            start == 0 || bytes@[start - 1] == SLASH,
            forall|a: int, b: int| a < start && #[trigger] is_segment(bytes@, a, b)
                ==> !bad_segment(bytes@.subrange(a, b)),
        decreases bytes@.len() - start,
    ))]
    loop {
        let end = segment_end(bytes, start);
        let decoded = percent_decode(&bytes[start..end]);
        #[cfg(verus_only)]
        proof! {
            assert(is_segment(bytes@, start as int, end as int));
        }
        if decoded.len() > MAX_SEGMENT_BYTES || contains_zero(&decoded) {
            return true;
        }
        if end == bytes.len() {
            return false;
        }
        start = end + 1;
    }
}

/// The index of the first `/` at or after `index`, or the length of `path`.
#[cfg_attr(verus_only, verus_verify)]
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        requires
            index <= path@.len(),
        ensures
            index <= r <= path@.len(),
            r == path@.len() || path@[r as int] == SLASH,
            forall|k: int| index <= k < r ==> path@[k] != SLASH,
    )
)]
fn segment_end(path: &[u8], index: usize) -> usize {
    let mut end = index;
    #[cfg_attr(verus_only, verus_spec(
        invariant
            index <= end <= path@.len(),
            forall|k: int| index <= k < end ==> path@[k] != SLASH,
        decreases path@.len() - end,
    ))]
    while end < path.len() && path[end] != b'/' {
        end += 1;
    }
    end
}

/// Whether `bytes` holds byte 0.
#[cfg_attr(verus_only, verus_verify)]
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        ensures
            r == bytes@.contains(0u8),
    )
)]
fn contains_zero(bytes: &[u8]) -> bool {
    let mut index = 0;
    #[cfg_attr(verus_only, verus_spec(
        invariant
            index <= bytes@.len(),
            forall|k: int| 0 <= k < index ==> bytes@[k] != 0,
        decreases bytes@.len() - index,
    ))]
    while index < bytes.len() {
        if bytes[index] == 0 {
            return true;
        }
        index += 1;
    }
    false
}

/// The bytes of `segment` with each `%` escape replaced by the byte it stands for (005 FR-001).
#[cfg_attr(verus_only, verus_verify)]
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        ensures
            r@ =~= spec_decode(segment@), // 005 FR-001
            r.len() <= segment.len(), // 005 FR-001
    )
)]
fn percent_decode(segment: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(segment.len());
    let mut index = 0;
    #[cfg_attr(verus_only, verus_spec(
        invariant
            index <= segment@.len(),
            decoded@.len() <= index,
            spec_decode(segment@) =~= decoded@ + spec_decode_from(segment@, index as int),
        decreases segment@.len() - index,
    ))]
    while index < segment.len() {
        let escape = if segment.len() - index > 2 {
            escape_value(segment[index + 1], segment[index + 2])
        } else {
            None
        };
        match (segment[index], escape) {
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

/// Base of the two digits of a `%` escape.
#[cfg_attr(verus_only, verus_verify)]
const HEX_RADIX: u8 = 16;
/// Value of hex digit `a` or `A`.
#[cfg_attr(verus_only, verus_verify)]
const HEX_LETTER_OFFSET: u8 = 10;

/// The byte that `u8::from_str_radix(pair, 16)` reads from the two bytes after a `%`: two hex
/// digits, or `+` and one hex digit; else `None`.
#[cfg_attr(verus_only, verus_verify)]
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        ensures
            r == spec_escape(first, second), // 005 FR-001
    )
)]
fn escape_value(first: u8, second: u8) -> Option<u8> {
    match (first, hex_digit(first), hex_digit(second)) {
        (_, Some(high), Some(low)) => Some(high * HEX_RADIX + low),
        (b'+', None, Some(low)) => Some(low),
        _ => None,
    }
}

/// The value 0–15 of hex digit `byte` in either case, or `None`.
#[cfg_attr(verus_only, verus_verify)]
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        ensures
            r == if is_hex(byte) { Some(hex_value(byte) as u8) } else { None }, // 005 FR-001
    )
)]
fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + HEX_LETTER_OFFSET),
        b'A'..=b'F' => Some(byte - b'A' + HEX_LETTER_OFFSET),
        _ => None,
    }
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

// Proof statements (constitution XI, 005 research R4): the rules as the spec words them, not as
// the loops compute them. Only `cargo verus` sees this block.
#[cfg(verus_only)]
verus! {

/// Byte `%`, which starts an escape.
pub open spec const PERCENT: u8 = 0x25;
/// Byte `+`: `u8::from_str_radix` accepts one leading `+` (005 FR-001).
pub open spec const PLUS: u8 = 0x2b;

/// `b` is a hex digit: `0`–`9`, `A`–`F`, or `a`–`f`.
pub open spec fn is_hex(b: u8) -> bool {
    (0x30 <= b && b <= 0x39) || (0x41 <= b && b <= 0x46) || (0x61 <= b && b <= 0x66)
}

/// The value 0–15 of hex digit `b`.
pub open spec fn hex_value(b: u8) -> int {
    if 0x30 <= b && b <= 0x39 {
        b - 0x30
    } else if 0x41 <= b && b <= 0x46 {
        b - 0x41 + 10
    } else {
        b - 0x61 + 10
    }
}

/// The byte that the two bytes after a `%` stand for: two hex digits in either case, or `+` and
/// one hex digit; else none (005 FR-001).
pub open spec fn spec_escape(first: u8, second: u8) -> Option<u8> {
    if is_hex(first) && is_hex(second) {
        Some((16 * hex_value(first) + hex_value(second)) as u8)
    } else if first == PLUS && is_hex(second) {
        Some(hex_value(second) as u8)
    } else {
        None
    }
}

/// 005 FR-001 from index `i`, left to right: a `%` with two more bytes whose escape value exists
/// gives that byte and skips 3 bytes; any other byte is kept and skips 1.
pub open spec fn spec_decode_from(s: Seq<u8>, i: int) -> Seq<u8>
    decreases s.len() - i,
{
    if i < 0 || i >= s.len() {
        Seq::empty()
    } else if s[i] == PERCENT && i + 3 <= s.len() && spec_escape(s[i + 1], s[i + 2]) is Some {
        seq![spec_escape(s[i + 1], s[i + 2])->0] + spec_decode_from(s, i + 3)
    } else {
        seq![s[i]] + spec_decode_from(s, i + 1)
    }
}

/// The decoded bytes of segment `s` (005 FR-001).
pub open spec fn spec_decode(s: Seq<u8>) -> Seq<u8> {
    spec_decode_from(s, 0)
}

/// Most decoded bytes of a readable segment: 255 (`NAME_MAX`), 005 FR-002.
pub open spec const SPEC_MAX_SEGMENT_BYTES: int = 255;
/// Fewest raw bytes of an unreadable path: 4096 (`PATH_MAX`), 005 FR-002.
pub open spec const SPEC_MAX_PATH_BYTES: int = 4096;
/// Byte `/`, which ends a segment.
pub open spec const SLASH: u8 = 0x2f;

/// `p[a..b]` is a segment (005 spec, Key Entities): it starts at the path start or after a `/`,
/// ends at the path end or before a `/`, and holds no `/`. Empty segments count.
pub open spec fn is_segment(p: Seq<u8>, a: int, b: int) -> bool {
    &&& 0 <= a <= b <= p.len()
    &&& (a == 0 || p[a - 1] == SLASH)
    &&& (b == p.len() || p[b] == SLASH)
    &&& forall|k: int| a <= k < b ==> p[k] != SLASH
}

/// Segment `seg` decodes to more than `SPEC_MAX_SEGMENT_BYTES` bytes, or to byte 0 (005 FR-002).
pub open spec fn bad_segment(seg: Seq<u8>) -> bool {
    spec_decode(seg).len() > SPEC_MAX_SEGMENT_BYTES || spec_decode(seg).contains(0u8)
}

/// 005 FR-002: path `p` has at least `SPEC_MAX_PATH_BYTES` raw bytes, or some segment is bad.
pub open spec fn spec_unreadable(p: Seq<u8>) -> bool {
    ||| p.len() >= SPEC_MAX_PATH_BYTES
    ||| exists|a: int, b: int| #[trigger] is_segment(p, a, b) && bad_segment(p.subrange(a, b))
}

} // verus!

/// Example tests of each stated case (005 FR-004): written on the code of commit `12d34bb`, before
/// the proof rewrite, so they pin its behavior. Names follow the spec scenarios.
#[cfg(test)]
mod tests {
    use super::*;

    fn decode(segment: &str) -> Vec<u8> {
        percent_decode(segment.as_bytes())
    }

    /// A path of `length` raw bytes: `/` segments of 99 `a` bytes, then one `last` segment padded
    /// with `a` to the exact length.
    fn path_of(length: usize, last: &str) -> String {
        let full = format!("/{}", "a".repeat(99));
        let mut path = full.repeat((length - 1 - last.len()) / full.len());
        path.push('/');
        path.push_str(last);
        path.push_str(&"a".repeat(length - path.len()));
        assert_eq!(path.len(), length);
        path
    }

    #[test]
    fn us1_02_hex_escapes_decode_in_either_case() {
        assert_eq!(decode("%41"), b"A");
        assert_eq!(decode("%2f"), b"/");
        assert_eq!(decode("%2F"), b"/");
    }

    #[test]
    fn us1_03_plus_and_one_hex_digit_decodes() {
        assert_eq!(decode("%+0"), [0]);
        assert_eq!(decode("%+a"), [10]);
    }

    #[test]
    fn us1_04_incomplete_or_non_hex_escapes_are_kept() {
        for segment in ["%", "%4", "%zz", "%-1", "% 1", "%1 "] {
            assert_eq!(decode(segment), segment.as_bytes(), "{segment:?}");
        }
    }

    #[test]
    fn us1_05_a_kept_percent_starts_the_next_escape_and_no_byte_is_decoded_twice() {
        assert_eq!(decode("%%41"), b"%A");
        assert_eq!(decode("%2541"), b"%41");
    }

    /// The rewrite for Verus (005 research R2) reads escapes as the code of `12d34bb` did.
    #[test]
    fn escape_value_matches_from_str_radix_for_every_byte_pair() {
        for first in u8::MIN..=u8::MAX {
            for second in u8::MIN..=u8::MAX {
                let old = std::str::from_utf8(&[first, second])
                    .ok()
                    .and_then(|pair| u8::from_str_radix(pair, 16).ok());
                assert_eq!(escape_value(first, second), old, "{first} {second}");
            }
        }
    }

    #[test]
    fn us2_01_a_4096_byte_path_is_unreadable() {
        let path = "/a".repeat(2048);
        assert_eq!(path.len(), 4096);
        assert!(unreadable(&path));
        assert!(unreadable(&format!("{path}/")));
    }

    #[test]
    fn us2_02_a_4095_byte_path_depends_on_its_segments() {
        assert!(!unreadable(&path_of(4095, "")));
        assert!(unreadable(&path_of(4095, "%00")));
    }

    #[test]
    fn us2_03_255_decoded_bytes_are_readable() {
        assert!(!unreadable(&format!("/{}", "a".repeat(255))));
        let escaped = format!("/{}%61", "a".repeat(254));
        assert_eq!(escaped.len(), 1 + 257);
        assert!(!unreadable(&escaped));
    }

    #[test]
    fn us2_04_256_decoded_bytes_are_unreadable() {
        assert!(unreadable(&format!("/{}", "a".repeat(256))));
        assert!(unreadable(&format!("/{}%61", "a".repeat(255))));
    }

    #[test]
    fn us2_05_nul_bytes_are_unreadable() {
        assert!(unreadable("/%00"));
        assert!(unreadable("/%+0"));
    }

    #[test]
    fn us2_06_a_decoded_slash_does_not_split_a_segment() {
        assert!(!unreadable("/a%2Fb"));
        assert_eq!(decode("a%2Fb"), b"a/b");
    }

    #[test]
    fn us2_07_empty_segments_are_readable() {
        for path in ["/", "", "//a"] {
            assert!(!unreadable(path), "{path:?}");
        }
    }
}
