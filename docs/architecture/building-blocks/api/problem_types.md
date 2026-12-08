---
type: Building Block
title: api::problem_types
description: The single source of every problem type identifier, with its title and HTTP status.
tags: ["05", api]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: problem-types
    resource: ../../../../crates/api/src/problem_types.rs
    title: Module problem_types
  - id: research-r7
    resource: ../../../../specs/001-tasklists-tracer/research.md#r7-api-shape-and-errors-principle-vi
    title: Research 001 R7, API shape and errors
---

# api::problem_types

Each `ProblemType` constant holds a type URI, a title, and an HTTP status. The module is the single source of every problem type URI.[^problem-types] The URIs are documented in [`openapi/openapi.yaml`](../../../../openapi/openapi.yaml).[^problem-types] Read the list in [`problem_types.rs`](../../../../crates/api/src/problem_types.rs).

The module is part of the [api building block](../api.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [API shape and errors decision](../../decisions/001-r7.md) and [Principle IX](../../principles/ix-single-source-of-truth.md).[^research-r7]

# Used by

[`api::problem`](problem.md), [`api::extract`](extract.md), [`api::rate_limit`](rate_limit.md), and [`api::routes`](routes.md) build problems from these constants.[^problem-types]

[^problem-types]: Module problem_types

[^research-r7]: Research 001 R7, API shape and errors
