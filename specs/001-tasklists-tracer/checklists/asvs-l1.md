# OWASP ASVS 5.0 Level 1: Tasklists Tracer

**Feature**: `001-tasklists-tracer` | **Standard**: OWASP ASVS 5.0.0, Level 1 (70 requirements)
**Source**: `OWASP_Application_Security_Verification_Standard_5.0.0_en.flat.json` (release `v5.0.0_release`)
**Checked**: 2026-12-05, on branch `001-tasklists-tracer`; updated 2026-12-05 after T143–T150

Status values:

- **Met**: linked evidence in this repository proves it
- **Not applicable**: the feature has no such function; the reason is given
- **Accepted risk**: not met as written; the decision and its mitigations are recorded in research
- **Gap**: not proven; each gap has a task (`tasks.md`: T142 for TLS, T173 for V15.2.1)

Paths are relative to the repository root.
This file is a status table, not a requirements-quality checklist: it has no checkboxes.

## Summary

| Status | Count |
|--------|-------|
| Met | 25 |
| Not applicable | 40 |
| Accepted risk | 1 |
| Gap | 4 |

## V1 Encoding and Sanitization

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V1.2.1 | Context-relevant output encoding (HTML, headers) | Met | UI text is rendered only through Svelte interpolation (escaped); `{@html}` fails lint via `svelte/no-at-html-tags` in `svelte.configs.recommended` (`ui/eslint.config.js:22`); headers are built with typed `HeaderValue` (`crates/api/src/app.rs:187`) |
| V1.2.2 | URL-encode untrusted data; only safe URL protocols | Met | API paths are built by `openapi-fetch` from typed path parameters (`ui/src/lib/api/client.ts:80`), which applies `encodeURIComponent`; the UI renders no user-supplied URLs |
| V1.2.3 | Encode when building JavaScript or JSON | Met | All JSON bodies are serialized by `serde_json` from DTOs (`crates/api/src/dto.rs:44`, `crates/api/src/dto.rs:56`); `crates/api/tests/dto.rs` |
| V1.2.4 | Parameterized database queries | Met | Every query is a file in `crates/repository/queries/` with `$n` parameters; no `format!` in `crates/repository/src/`; only `repository` may depend on `sqlx` (`deny.toml` bans, Principle IX) |
| V1.2.5 | Protect against OS command injection | Met | No process execution in any crate (no `std::process::Command`); the image has no shell (`tests/container/structure-test.yaml`, "no shell") |
| V1.3.1 | Sanitize WYSIWYG HTML input | Not applicable | No rich-text or HTML input; titles are plain text |
| V1.3.2 | No `eval()` or dynamic code execution | Met | No `eval` or `new Function` in `ui/src/`; CSP `script-src 'self'` without `'unsafe-eval'` (`ui/vite.config.ts:25`) |
| V1.5.1 | Restrictive XML parser configuration | Not applicable | No XML input; no XML parser crate in `Cargo.lock`; the API accepts JSON only |

## V2 Validation and Business Logic

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V2.1.1 | Documented input validation rules | Met | `specs/001-tasklists-tracer/data-model.md` (title rules per entity); `specs/001-tasklists-tracer/contracts/openapi.yaml` limits, checked against the domain by `crates/api/tests/limits_match_openapi.rs` |
| V2.2.1 | Validate input against business expectations | Met | `crates/api/tests/lists_http.rs` (`us1_03_04_title_validation`, `us1_24_title_with_nul_is_rejected`), `crates/api/tests/tasks_http.rs` (`us1_08_09_10_title_validation`), `crates/api/tests/status_http.rs` (`unknown_status_or_field_is_400`); unknown fields rejected (`deny_unknown_fields`, `crates/api/src/dto.rs:12`) |
| V2.2.2 | Validation at a trusted service layer | Met | Validation lives in the `domain` value objects, called by the API; the API tests above send invalid input directly, without the UI |
| V2.3.1 | Business flows in the expected step order | Not applicable | No multi-step flows; each operation is a single request |

## V3 Web Frontend Security

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V3.2.1 | Prevent rendering content in the wrong context | Met | `/api` responses add `sandbox` to the CSP (`sandbox_api`, `crates/api/src/app.rs:109`); test `api_responses_are_sandboxed_and_the_ui_is_not` (`crates/api/tests/static_files.rs:206`) → T148 |
| V3.2.2 | Text rendered with safe functions | Met | Svelte text interpolation sets text nodes; `{@html}` is a lint error (`ui/eslint.config.js:22`, `just lint`) |
| V3.3.1 | Cookies use `Secure` and a `__Host-`/`__Secure-` prefix | Not applicable | The application sets no cookies (no `Set-Cookie` in `crates/api/src/`); "Your lists" uses `localStorage` |
| V3.4.1 | HSTS header, max-age ≥ 1 year | Met | `Strict-Transport-Security: max-age=31536000` on every response (`crates/api/src/app.rs:36`, `:195`); checked by `assert_security_headers` (`crates/api/tests/static_files.rs:34`); no `includeSubDomains` or `preload` until a domain exists → T143 |
| V3.4.2 | CORS `Access-Control-Allow-Origin` fixed or allowlisted | Met | No CORS layer in the router (`crates/api/src/app.rs:137`); single origin by design (`specs/001-tasklists-tracer/research.md`, R9 rationale: "one origin, no CORS") |
| V3.5.1 | Anti-forgery if CORS preflight is not relied on | Not applicable | The application relies on the CORS preflight; see V3.5.2 |
| V3.5.2 | Sensitive calls cannot avoid a CORS preflight | Met | Every write requires the non-safelisted `Idempotency-Key` header (`crates/api/tests/lists_http.rs:120`, `crates/api/tests/status_http.rs:282`); status changes also require `If-Match` (`crates/api/tests/status_http.rs:229`); no CORS headers allow the preflight (V3.4.2) |
| V3.5.3 | Sensitive functions use non-safe HTTP methods | Met | Writes are `POST` and `PUT` only; `GET` only reads (`crates/api/src/app.rs:140`) |

## V4 API and Web Service

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V4.1.1 | `Content-Type` matches content, with charset for text types | Met | HTML is `text/html; charset=utf-8` (`html_charset`, `crates/api/src/static_files.rs:126`), `/metrics` is `text/plain; version=0.0.4; charset=utf-8` (`crates/api/src/telemetry.rs:155`); JSON is UTF-8 by definition; tests `html_responses_declare_utf8` (`crates/api/tests/static_files.rs:192`), `the_metrics_listener_serves_only_metrics_as_utf8_text` (`crates/api/tests/metrics.rs:196`) → T146 |
| V4.4.1 | WebSocket over TLS | Not applicable | No WebSockets; live updates are out of scope (spec, Assumptions) |

## V5 File Handling

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V5.2.1 | Accept only files of a processable size | Not applicable | No file upload |
| V5.2.2 | Validate uploaded file extension and content | Not applicable | No file upload |
| V5.3.1 | Uploaded files not executed as server code | Not applicable | No file upload |
| V5.3.2 | File paths from trusted data; no path traversal | Met | `ServeDir` serves from the request path (`crates/api/src/static_files.rs:21`); raw requests with `..`, `%2e%2e`, mixed case, `%2f`, backslash and `%5c` cannot leave the UI directory: `traversal_segments_cannot_read_outside_the_ui_directory` (`crates/api/tests/static_files.rs:242`) → T147 |

## V6 Authentication

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V6.1.1 | Documented anti-automation for credential attacks | Not applicable | No sign-in or credentials (FR-021, spec Assumptions) |
| V6.2.1 | Passwords at least 8 characters | Not applicable | No passwords (FR-021) |
| V6.2.2 | Users can change their password | Not applicable | No passwords (FR-021) |
| V6.2.3 | Password change requires the current password | Not applicable | No passwords (FR-021) |
| V6.2.4 | Passwords checked against common passwords | Not applicable | No passwords (FR-021) |
| V6.2.5 | No password composition rules | Not applicable | No passwords (FR-021) |
| V6.2.6 | Password fields use `type=password` | Not applicable | No passwords (FR-021) |
| V6.2.7 | Paste and password managers permitted | Not applicable | No passwords (FR-021) |
| V6.2.8 | Password verified exactly as received | Not applicable | No passwords (FR-021) |
| V6.3.1 | Credential-stuffing controls implemented | Not applicable | No credentials (FR-021) |
| V6.3.2 | No default user accounts | Not applicable | No user accounts (FR-021) |
| V6.4.1 | Secure initial passwords and activation codes | Not applicable | No accounts (FR-021) |
| V6.4.2 | No password hints or secret questions | Not applicable | No accounts (FR-021) |

## V7 Session Management

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V7.2.1 | Session tokens verified by a trusted backend | Not applicable | No sessions (FR-021) |
| V7.2.2 | Dynamically generated session tokens | Not applicable | No sessions (FR-021) |
| V7.2.3 | Reference tokens from a CSPRNG, ≥ 128 bits | Not applicable | No session tokens; list IDs act as access secrets and are UUIDv4 (`crates/api/src/system.rs:29`), see V8.2.2 |
| V7.2.4 | New session token on authentication | Not applicable | No sessions (FR-021) |
| V7.4.1 | Terminated sessions cannot be used | Not applicable | No sessions (FR-021) |
| V7.4.2 | Sessions terminated when an account is disabled | Not applicable | No accounts (FR-021) |

## V8 Authorization

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V8.1.1 | Documented function- and data-level access rules | Met | `specs/001-tasklists-tracer/spec.md` FR-021 (anyone with a list's address may view and change it), FR-022 (random, unguessable address); `specs/001-tasklists-tracer/plan.md:65` |
| V8.2.1 | Function-level access restricted to permitted consumers | Met | `/metrics` is served only on the internal listener (`metrics_router`, `crates/api/src/app.rs:104`; `crates/api/src/server.rs:127`), default `127.0.0.1:9090` (`crates/api/src/config.rs:83`); compose publishes only 8080; the public router reserves `/metrics` as `404`, so the UI fallback never answers it (`crates/api/src/app.rs:157`; `the_public_listener_does_not_serve_metrics` with a UI build, `crates/api/tests/metrics.rs:181`); research R13 states who may read it → T144 |
| V8.2.2 | Data-level access restricted (IDOR, BOLA) | Met | Tasks are read and changed only together with their list ID (`crates/repository/queries/select_task.sql`, `crates/repository/queries/update_task_status.sql`: `AND list_id = $2`); a task addressed under another list is `404` (`crates/api/tests/status_http.rs:325`); random addresses open no list (`crates/repository/tests/address_guessing.rs:17`, SC-007) |
| V8.3.1 | Authorization enforced at a trusted service layer | Met | Same evidence as V8.2.2: the list-ID scope is enforced in the repository queries, not in the UI |

## V9 Self-contained Tokens

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V9.1.1 | Token signature or MAC validated | Not applicable | No self-contained tokens (FR-021) |
| V9.1.2 | Token algorithms from an allowlist | Not applicable | No self-contained tokens (FR-021) |
| V9.1.3 | Token keys from trusted sources | Not applicable | No self-contained tokens (FR-021) |
| V9.2.1 | Token validity time span enforced | Not applicable | No self-contained tokens (FR-021) |

## V10 OAuth and OIDC

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V10.4.1 | Redirect URIs from an exact allowlist | Not applicable | No OAuth authorization server |
| V10.4.2 | Authorization code used only once | Not applicable | No OAuth authorization server |
| V10.4.3 | Authorization code short-lived | Not applicable | No OAuth authorization server |
| V10.4.4 | Only needed grants per client | Not applicable | No OAuth authorization server |
| V10.4.5 | Refresh token replay mitigated | Not applicable | No OAuth authorization server |

## V11 Cryptography

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V11.3.1 | No insecure block modes or padding | Not applicable | The application encrypts nothing; transport encryption is covered by V12 |
| V11.3.2 | Only approved ciphers and modes | Not applicable | The application encrypts nothing; transport encryption is covered by V12 |
| V11.4.1 | Only approved hash functions | Met | Application code uses SHA-256 only (`crates/api/src/routes/lists.rs:80`); compose pins `scram-sha-256` for storing and checking database passwords (`compose.yaml:87`–`:92`); `md-5` stays in `Cargo.lock` as unused driver support; the test containers use trust auth (research R13) → T145 |

## V12 Secure Communication

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V12.1.1 | Only TLS 1.2 and 1.3 enabled | Gap | The API serves plain HTTP on port 8080; no TLS termination is defined for deployment; deferred to deployment → T142 |
| V12.2.1 | TLS for all external-facing HTTP services | Gap | As V12.1.1; deferred to deployment → T142 |
| V12.2.2 | Publicly trusted TLS certificates | Gap | As V12.1.1; deferred to deployment → T142 |

## V13 Configuration

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V13.4.1 | No source control metadata deployed | Met | `.git/` is excluded from the build context (`.dockerignore`); the image holds only the binary and the UI build, checked by `tests/container/structure-test.yaml` ("no source directory", "no crates source", "no UI source") in `just image-check` |

## V14 Data Protection

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V14.2.1 | No sensitive data in URLs or query strings | Accepted risk | The list ID is the access secret (FR-022) and is part of every list URL by design (FR-021). Accepted with mitigations: `Referrer-Policy: no-referrer` (`crates/api/src/app.rs:31`), request paths kept out of logs (`crates/api/tests/log_privacy.rs`), random UUIDv4 IDs; decision in research R1 → T149 |
| V14.3.1 | Authenticated data cleared from client storage | Not applicable | No authentication or sessions (FR-021); "Your lists" keeps list IDs in `localStorage` by design (US3) |

## V15 Secure Coding and Architecture

| ID | Requirement | Status | Evidence or reason |
|----|-------------|--------|--------------------|
| V15.1.1 | Documented remediation time frames for vulnerable components | Met | `SECURITY.md`: fix critical within 7 days, high within 30, medium and low within 90; update dependencies at least monthly → T150 |
| V15.2.1 | Components within the documented time frames | Gap | `just lint` finds 0 open findings today: `cargo-deny` advisories (all severities, Rust) and Trivy on `ui/` (HIGH and CRITICAL only); medium and low npm findings are not checked, and the monthly update has no automation → T173 |
| V15.3.1 | Return only the required fields | Met | Responses are explicit DTOs, not storage rows (`crates/api/src/dto.rs:44`, `crates/api/src/dto.rs:56`); response shapes checked against `contracts/openapi.yaml` by Schemathesis (`just contract`) |
