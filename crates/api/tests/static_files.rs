//! Static UI serving (research R9): precompressed files, SPA fallback, cache and security
//! headers on every response.

mod common;

use std::fs;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use api::problem_types;
use common::{Injected, TestServer, UNREACHABLE_DATABASE_URL, client, problem, state, test_config};

const INDEX: &str = "<!doctype html><title>app</title>";
const INDEX_BR: &[u8] = b"brotli-bytes";
const INDEX_GZ: &[u8] = b"gzip-bytes";
const ASSET: &str = "_app/immutable/entry/start.js";
const ASSET_BODY: &str = "export {};";

async fn server() -> (TestServer, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("index.html"), INDEX).unwrap();
    fs::write(dir.path().join("index.html.br"), INDEX_BR).unwrap();
    fs::write(dir.path().join("index.html.gz"), INDEX_GZ).unwrap();
    let asset = dir.path().join(ASSET);
    fs::create_dir_all(asset.parent().unwrap()).unwrap();
    fs::write(&asset, ASSET_BODY).unwrap();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    (
        TestServer::start(state(config, &Injected::seeded(31))).await,
        dir,
    )
}

fn assert_security_headers(response: &reqwest::Response) {
    let headers = response.headers();
    assert!(
        headers.contains_key("content-security-policy"),
        "CSP on {}",
        response.url()
    );
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert!(headers.contains_key("referrer-policy"));
    assert_eq!(
        headers["strict-transport-security"],
        "max-age=31536000",
        "HSTS on {}",
        response.url()
    );
}

#[tokio::test]
async fn precompressed_file_follows_accept_encoding() {
    let (server, _dir) = server().await;
    for (encoding, body) in [("br", INDEX_BR), ("gzip", INDEX_GZ)] {
        let response = client()
            .get(server.url("/"))
            .header("accept-encoding", encoding)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["content-encoding"], encoding);
        assert_security_headers(&response);
        assert_eq!(response.bytes().await.unwrap().as_ref(), body);
    }
    let plain = client().get(server.url("/")).send().await.unwrap();
    assert_eq!(plain.text().await.unwrap(), INDEX);
}

#[tokio::test]
async fn unknown_non_api_path_serves_index_without_caching() {
    let (server, _dir) = server().await;
    let response = client()
        .get(server.url("/lists/3f2b8c1e-5d4a-4c7e-9b1f-2a6d8e0c4b19"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "no-cache");
    assert_security_headers(&response);
    assert_eq!(response.text().await.unwrap(), INDEX);
}

#[tokio::test]
async fn immutable_assets_are_cached_for_a_year() {
    let (server, _dir) = server().await;
    let response = client()
        .get(server.url(&format!("/{ASSET}")))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(
        response.headers()["cache-control"],
        "public, max-age=31536000, immutable"
    );
    assert_security_headers(&response);
    assert_eq!(response.text().await.unwrap(), ASSET_BODY);
}

#[tokio::test]
async fn missing_immutable_asset_is_404_not_cached_index() {
    // A stale page after a redeploy asks for an old hash; serving `index.html` with the
    // immutable header would cache HTML under that URL for a year.
    let (server, _dir) = server().await;
    let response = client()
        .get(server.url("/_app/immutable/entry/start.OLDHASH.js"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
    let cache_control = response
        .headers()
        .get("cache-control")
        .map_or_else(String::new, |value| value.to_str().unwrap().to_owned());
    assert!(!cache_control.contains("immutable"), "got: {cache_control}");
    assert_security_headers(&response);
    assert_ne!(response.text().await.unwrap(), INDEX);
}

#[tokio::test]
async fn unknown_api_path_is_a_404_problem() {
    let (server, _dir) = server().await;
    for path in ["/api/v1/nothing", "/api/v2/lists", "/api"] {
        let response = client().get(server.url(path)).send().await.unwrap();
        assert_eq!(response.status(), 404, "{path}");
        assert_security_headers(&response);
        let body = problem(response).await;
        assert_eq!(body["status"], 404);
        assert_eq!(body["type"], problem_types::NOT_FOUND.uri);
    }
}

#[tokio::test]
async fn paths_the_file_system_rejects_fall_back_like_any_unknown_path() {
    // A segment over 255 bytes, a NUL byte, and a path over 4 KiB make the file system fail;
    // each is "not found" and gets the SPA fallback (R9), never a 500.
    let (server, _dir) = server().await;
    let long_segment = format!("/{}", "a".repeat(300));
    let long_path = format!("/{}", "a/".repeat(2500));
    for (method, path) in [
        ("GET", long_segment.as_str()),
        ("HEAD", "/%00"),
        ("GET", "/%00"),
        ("GET", long_path.as_str()),
    ] {
        let response = client()
            .request(method.parse().unwrap(), server.url(path))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{method} {}", &path[..4]);
        assert_eq!(response.headers()["cache-control"], "no-cache");
        assert_security_headers(&response);
    }
    let missing_asset = format!("/_app/immutable/{}", "a".repeat(300));
    let response = client()
        .get(server.url(&missing_asset))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
}

/// Longest file name Linux accepts (`NAME_MAX`), in bytes.
const NAME_MAX_BYTES: usize = 255;
const LONGEST_NAME_BODY: &str = "a file with the longest name";

/// US3.2, FR-009: a name of exactly `NAME_MAX_BYTES` is readable, so the file is served, not
/// the SPA fallback. A percent-encoded byte counts as one decoded byte (edge case).
#[tokio::test]
async fn us3_02_a_255_byte_file_name_is_served() {
    let (server, dir) = server().await;
    let name = "a".repeat(NAME_MAX_BYTES);
    fs::write(dir.path().join(&name), LONGEST_NAME_BODY).unwrap();
    let encoded = format!("{}%61", &name[..NAME_MAX_BYTES - 1]);
    for path in [&name, &encoded] {
        let response = client()
            .get(server.url(&format!("/{path}")))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{} bytes", path.len());
        assert_eq!(
            response.text().await.unwrap(),
            LONGEST_NAME_BODY,
            "{} bytes",
            path.len()
        );
    }
}

#[tokio::test]
async fn static_responses_vary_on_accept_encoding() {
    let (server, _dir) = server().await;
    for path in ["/", &format!("/{ASSET}"), "/lists/unknown"] {
        for encoding in [None, Some("br")] {
            let mut request = client().get(server.url(path));
            if let Some(encoding) = encoding {
                request = request.header("accept-encoding", encoding);
            }
            let response = request.send().await.unwrap();
            assert_eq!(response.status(), 200, "{path}");
            let vary = response
                .headers()
                .get_all("vary")
                .iter()
                .map(|value| value.to_str().unwrap().to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join(",");
            assert!(
                vary.contains("accept-encoding"),
                "{path} {encoding:?}: {vary}"
            );
        }
    }
}

#[tokio::test]
async fn html_responses_declare_utf8() {
    let (server, _dir) = server().await;
    for path in ["/", "/lists/unknown", "/index.html"] {
        let response = client().get(server.url(path)).send().await.unwrap();
        assert_eq!(response.status(), 200, "{path}");
        assert_eq!(
            response.headers()["content-type"],
            "text/html; charset=utf-8",
            "{path}"
        );
    }
}

#[tokio::test]
async fn api_responses_are_sandboxed_and_the_ui_is_not() {
    let (server, _dir) = server().await;
    for path in ["/api/v1/nothing", "/api"] {
        let response = client().get(server.url(path)).send().await.unwrap();
        let policy = response.headers()["content-security-policy"]
            .to_str()
            .unwrap()
            .to_owned();
        assert!(
            policy.split("; ").any(|directive| directive == "sandbox"),
            "{path}: {policy}"
        );
        assert!(
            policy.contains("frame-ancestors 'none'"),
            "{path}: {policy}"
        );
    }
    let page = client().get(server.url("/")).send().await.unwrap();
    let policy = page.headers()["content-security-policy"].to_str().unwrap();
    assert!(!policy.contains("sandbox"), "UI page sandboxed: {policy}");
}

const SECRET: &str = "outside-the-ui-directory";

/// Sends `GET path` as written on the wire: an HTTP client would normalize the dots away.
async fn raw_get(server: &TestServer, path: &str) -> String {
    let address = server.base.trim_start_matches("http://");
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    let request = format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await.unwrap();
    String::from_utf8_lossy(&response).into_owned()
}

#[tokio::test]
async fn traversal_segments_cannot_read_outside_the_ui_directory() {
    let root = tempfile::tempdir().unwrap();
    let ui = root.path().join("ui");
    fs::create_dir(&ui).unwrap();
    fs::write(ui.join("index.html"), INDEX).unwrap();
    fs::write(root.path().join("secret.txt"), SECRET).unwrap();
    let config = test_config(UNREACHABLE_DATABASE_URL, &ui, &[]);
    let server = TestServer::start(state(config, &Injected::seeded(32))).await;

    for path in [
        "/../secret.txt",
        "/%2e%2e/secret.txt",
        "/%2E%2e/secret.txt",
        "/%2e%2E/secret.txt",
        "/..%2fsecret.txt",
        "/%2e%2e%2fsecret.txt",
        "/..%2Fsecret.txt",
        "/a/../../secret.txt",
        "/_app/immutable/../../../secret.txt",
        "/_app/immutable/%2e%2e/%2e%2e/%2e%2e/secret.txt",
        "/..\\secret.txt",
        "/%5c..%5csecret.txt",
    ] {
        let response = raw_get(&server, path).await;
        assert!(!response.contains(SECRET), "{path} leaked: {response}");
    }
}
