---
type: Building Block
title: api::problem
description: RFC 9457 problem details built as problem JSON responses, with a middleware for bodies that other layers produce.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: problem
    resource: ../../../../crates/api/src/problem.rs
    title: Module problem
  - id: research-r7
    resource: ../../../../specs/001-tasklists-tracer/research.md#r7-api-shape-and-errors-principle-vi
    title: Research 001 R7, API shape and errors
---

# api::problem

`Problem` is one problem response. It has a type, an optional detail, extension members, and an optional retry delay.[^problem] It turns into an `application/problem+json` response.[^problem] A constructor builds the storage-unavailable problem with a retry delay.[^problem]

`middleware_problems` replaces the body of the payload-too-large and request-timeout responses that other layers produce.[^problem] The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [API shape and errors decision](../../decisions/001-r7.md).[^research-r7]

# Uses

- [`api::problem_types`](problem_types.md) for the problem kinds.[^problem]

[^problem]: Module problem

[^research-r7]: Research 001 R7, API shape and errors
