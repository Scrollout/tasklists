---
type: arc42 Section
title: 04 Solution Strategy
description: The core decisions that shape how Tasklists is built and the principles that enforce them.
tags: ["04"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution
    resource: ../../../.specify/memory/constitution.md
    title: Constitution (Principles I, IV, V, VI, IX, X, XI and the stack table)
  - id: plan-001
    resource: ../../../specs/001-tasklists-tracer/plan.md
    title: Plan 001, Summary
---

# Solution Strategy

# Approach

- One Rust process serves the JSON API and the prebuilt Svelte UI, at the paths of the "UI
  hosting" row of the [stack table](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).[^constitution] PostgreSQL stores lists, tasks, and idempotency keys.[^plan-001]
- The UI and the API share one origin, so no CORS is needed.[^constitution]
- The first feature is a tracer: a thin slice through every layer. Later features extend
  it.[^constitution]

# Strategy by goal

| Goal                | Decision                                                                                                                        | Source                          |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------------------------- |
| Testable domain     | Four backend crates, one per layer. Dependencies point inward only. A forbidden dependency fails the build.                     | Principle IV[^constitution]     |
| Correct concurrency | Concurrency is handled in the database: a row lock serializes adds, and a version compare-and-set rejects stale status changes. | Plan 001[^plan-001]             |
| Safe retries        | Each write carries an `Idempotency-Key`, stored in the same transaction.                                                        | Plan 001[^plan-001]             |
| Stable contract     | OpenAPI is written first. Errors use RFC 9457 Problem Details. Updates use `ETag` and `If-Match`.                               | Principle VI[^constitution]     |
| Verified rules      | TLA+ models check the design. Verus proofs check domain rules. Property tests hold the code to the same rules.                  | Principles V, XI[^constitution] |
| One definition      | Each value, query, and text is defined once. Limits are domain constants that OpenAPI repeats under test.                       | Principle IX[^constitution]     |
| Fast, small runtime | All compilation happens at image build. The runtime image holds only release artifacts.                                         | Principle X[^constitution]      |

# Technology choices

The stack table of the constitution lists each choice: language, HTTP server, database access,
database, UI framework, test tools, and container tooling.[^constitution] This section does not
copy it. Read the table in the [constitution](../../../.specify/memory/constitution.md). The
constraints that follow from it are in [Architecture Constraints](02-architecture-constraints.md).

# Related sections

- [Building Block View](05-building-block-view.md) shows the layers as building blocks.
- [Architecture Decisions](09-architecture-decisions.md) records the individual decisions.
- [Cross-cutting Concepts](08-cross-cutting-concepts.md) covers errors, concurrency, and
  idempotency in detail.

# Principle concepts

Each constitution principle has its own concept:

- [I. Tracer-First Delivery](../principles/i-tracer-first-delivery.md) - Delivery starts with one thin end-to-end slice that later features extend.
- [II. Traceable Requirements](../principles/ii-traceable-requirements.md) - Requirements, edge cases, and tests trace to each other.
- [III. Test-First](../principles/iii-test-first.md) - Tests come first, each layer has its own test level, and tests are deterministic.
- [IV. Layered Architecture](../principles/iv-layered-architecture.md) - Five layers with inward dependencies, enforced at compile time.
- [IX. Single Source of Truth](../principles/ix-single-source-of-truth.md) - One source per value, enforced by tooling.
- [V. Formally Verified Domain](../principles/v-formally-verified-domain.md) - TLA+ models check domain state and concurrency in the design.
- [VI. Contract-First API](../principles/vi-contract-first-api.md) - The OpenAPI document is written first and is the source of truth for the API.
- [VII. Resource Efficiency](../principles/vii-resource-efficiency.md) - Measured budgets and regression gates keep the system lean.
- [VIII. Container-Native Operations](../principles/viii-container-native-operations.md) - Every component runs as a minimal, locked-down container.
- [X. Build-Time Compilation](../principles/x-build-time-compilation.md) - All compilation and code generation happen during the image build, and generated code is not committed.
- [XI. Proved Domain Code](../principles/xi-proved-domain-code.md) - Rules in domain code carry Verus proofs, and unproved facts sit on a trusted list.

[^constitution]: Constitution (Principles I, IV, V, VI, IX, X, XI and the stack table)

[^plan-001]: Plan 001, Summary
