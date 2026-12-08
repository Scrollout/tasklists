---
type: Cross-cutting Concept
title: Error Responses
description: Every API error is an RFC 9457 Problem Details document with a stable type URI.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-vi
    resource: ../../../.specify/memory/constitution.md#vi-contract-first-api
    title: Constitution, Principle VI
  - id: constitution-ix
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
  - id: problem-types
    resource: ../../../crates/api/src/problem_types.rs
    title: crates/api/src/problem_types.rs
  - id: problem
    resource: ../../../crates/api/src/problem.rs
    title: crates/api/src/problem.rs
---

# Error Responses

The API returns errors as RFC 9457 Problem Details with the media type `application/problem+json`.[^constitution-vi] Each problem has a stable `type` URI.[^constitution-vi] This rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle VI](../principles/vi-contract-first-api.md).

One constants module in `api` defines every `type` URI.[^constitution-ix] [^problem-types] The OpenAPI document describes them.[^constitution-ix] See [problem_types](../building-blocks/api/problem_types.md) and [problem](../building-blocks/api/problem.md) for the blocks that apply the rule. Middleware responses for an oversized body or a timeout are replaced by the same document form.[^problem]

The rule follows [decision R7 of feature 001](../decisions/001-r7.md). The identifier rule also follows [Principle IX](../principles/ix-single-source-of-truth.md).

[^constitution-vi]: Constitution, Principle VI

[^constitution-ix]: Constitution, Principle IX

[^problem-types]: crates/api/src/problem_types.rs

[^problem]: crates/api/src/problem.rs
