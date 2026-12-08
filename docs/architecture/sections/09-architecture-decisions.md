---
type: arc42 Section
title: Architecture Decisions
description: Where the project records its architecture decisions, with the topic of each record.
tags: ["09"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Research of feature 001
  - id: research-002
    resource: ../../../specs/002-proved-domain/research.md
    title: Research of feature 002
  - id: research-003
    resource: ../../../specs/003-ui-property-tests/research.md
    title: Research of feature 003
  - id: research-004
    resource: ../../../specs/004-rust-test-hardening/research.md
    title: Research of feature 004
  - id: research-005
    resource: ../../../specs/005-verus-pilot/research.md
    title: Research of feature 005
  - id: research-006
    resource: ../../../specs/006-arc42-okf-docs/research.md
    title: Research of feature 006
---

The repository records decisions in two places. The constitution fixes the stack. Each feature holds a `research.md` file with one `R<N>` entry for each decision.

| Record                                      | Decides                                                                                                                                                  | Source                |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------- |
| Constitution, stack table                   | Language, framework, database, UI, hosting, formal methods, proofs, tests, containers, and tooling                                                       | [^constitution-stack] |
| `specs/001-tasklists-tracer/research.md`    | List address format, task order, duplicate submissions, concurrency, rate limit, API shape, UI architecture, formal model, configuration, and containers | [^research-001]       |
| `specs/002-proved-domain/research.md`       | How Verus proofs sit in product code, which functions are proved, planted bugs, tool pins, gate 10, and the trusted list                                 | [^research-002]       |
| `specs/003-ui-property-tests/research.md`   | Property tests of the UI with `fast-check`: seeds, generators, model-based tests, and planted bugs                                                       | [^research-003]       |
| `specs/004-rust-test-hardening/research.md` | Cleanup of test containers, sweep schedule under controlled time, the model for cleanup, and mutation runs on CI                                         | [^research-004]       |
| `specs/005-verus-pilot/research.md`         | Proofs for the static-path rules in `api`, proof statements, planted bugs, and the trusted list                                                          | [^research-005]       |
| `specs/006-arc42-okf-docs/research.md`      | This documentation: OKF bundle, checks, graph view, planted faults, and authoring rules                                                                  | [^research-006]       |

Decision concepts that split these records are not part of the bundle yet.

See also the [solution strategy](04-solution-strategy.md) and the [architecture constraints](02-architecture-constraints.md).

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^research-001]: Research of feature 001

[^research-002]: Research of feature 002

[^research-003]: Research of feature 003

[^research-004]: Research of feature 004

[^research-005]: Research of feature 005

[^research-006]: Research of feature 006
