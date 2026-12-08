---
type: Building Block
title: api::static_files
description: Serves the prebuilt UI with precompressed files, a single-page-app fallback, path guards, and cache headers by path.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: static-files
    resource: ../../../../crates/api/src/static_files.rs
    title: Module static_files
  - id: research-r9
    resource: ../../../../specs/001-tasklists-tracer/research.md#r9-ui-architecture-us1us3
    title: Research 001 R9, UI architecture
---

# api::static_files

The module serves the UI build from the static directory. It offers precompressed Brotli and gzip files and answers unknown non-API paths with `index.html`.[^static-files] A second service serves the content-hashed assets without that fallback, so a missing hash gives a not-found response.[^static-files] Two middleware functions set cache headers by path and the charset of HTML responses.[^static-files]

The module also holds a path check that finds paths the file system would reject: a NUL byte, a segment that is too long, or a path that is too long. The check has Verus proofs under [Principle XI](../../principles/xi-proved-domain-code.md).[^static-files]

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [UI architecture decision](../../decisions/001-r9.md).[^research-r9] The cache header values are defined in [`static_files.rs`](../../../../crates/api/src/static_files.rs).

# Uses

[`api::app`](app.md) calls it to build the router. The module uses no other module of the crate.[^static-files]

[^static-files]: Module static_files

[^research-r9]: Research 001 R9, UI architecture
