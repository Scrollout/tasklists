---
type: arc42 Section
title: 10 Quality Requirements
description: Quality goals of Tasklists with the place that defines each measure and the check that enforces it.
tags: ["10"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII (budget table)
  - id: constitution
    resource: ../../../.specify/memory/constitution.md
    title: Constitution, Principles III and V and Standards
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T142)
  - id: compare-budgets
    resource: ../../../scripts/compare-budgets.sh
    title: scripts/compare-budgets.sh
  - id: justfile
    resource: ../../../justfile
    title: justfile
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Spec 001, Success Criteria
  - id: security
    resource: ../../../SECURITY.md
    title: SECURITY.md
  - id: ci-doc
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI
---

Each quality goal below has a measure. The measure lives in one place. This section links to it
and never copies the value.

# Quality tree

| Quality                       | Measure                                                                                                                                                                   | Where defined                                                                                                                                                          | How checked                                                                                                                                                 |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Resource efficiency           | Image size, memory, latency, start time, UI script size, Lighthouse score, database memory                                                                                | [budget table](../../../.specify/memory/constitution.md#vii-resource-efficiency)[^constitution-vii]                                                                    | CI gate 9 (`perf`) measures `main` and the pull request on one runner[^ci-doc]                                                                              |
| No performance regression     | A regression against the `main` baseline fails CI, even within budget                                                                                                     | [Principle VII rules](../../../.specify/memory/constitution.md#vii-resource-efficiency)[^constitution-vii]                                                             | [`scripts/compare-budgets.sh`](../../../scripts/compare-budgets.sh) compares the two summaries[^compare-budgets]                                            |
| Test coverage                 | Line coverage for `domain`, `features`, and overall                                                                                                                       | Principle III of the [constitution](../../../.specify/memory/constitution.md); thresholds are variables of the [justfile](../../../justfile)[^constitution][^justfile] | `cargo llvm-cov` in the test recipe fails under the threshold[^justfile]                                                                                    |
| Test strength                 | Mutation score of `domain`                                                                                                                                                | Principle III; threshold is a variable of the [justfile](../../../justfile)[^constitution][^justfile]                                                                  | `cargo-mutants` and `scripts/check-mutation-score.sh`[^justfile]                                                                                            |
| Correctness of the domain     | Proved rules of `domain` and `api`                                                                                                                                        | [Principle XI](../../../.specify/memory/constitution.md); [trusted list](../../../proofs/trusted-list.md) for what is not proved[^constitution]                        | CI gate 10 (`verify`): Verus proofs and planted bugs[^ci-doc]                                                                                               |
| Correctness under concurrency | TLA+ models hold their properties                                                                                                                                         | Principle V of the [constitution](../../../.specify/memory/constitution.md)[^constitution]                                                                             | CI gate 4 (`tlc`)[^ci-doc]                                                                                                                                  |
| Security                      | OWASP ASVS level, security headers, and request body limit, as the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) set them | "Technology Stack & Engineering Standards" of the [constitution](../../../.specify/memory/constitution.md)[^constitution]                                              | No source in the repository describes one check of this measure. Open task T142 is an ASVS gap ([section 11](11-risks-and-technical-debts.md)).[^tasks-001] |
| Dependency freshness          | Fix time frames by severity                                                                                                                                               | [SECURITY.md](../../../SECURITY.md)[^security]                                                                                                                         | `just lint` runs `cargo deny check` and Trivy for HIGH and CRITICAL findings[^security]                                                                     |
| Accessibility                 | WCAG level and `axe-core` result, as the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) set them                           | Standards of the [constitution](../../../.specify/memory/constitution.md)[^constitution]                                                                               | CI gate 8: Playwright with `axe-core`[^justfile]                                                                                                            |
| Tooling parity                | Editor, pre-commit, and CI report the same findings                                                                                                                       | "Tooling parity" of the [constitution](../../../.specify/memory/constitution.md)[^constitution]                                                                        | `just lint` is the command of CI gate 1[^ci-doc]                                                                                                            |

# Quality scenarios

The success criteria of each feature spec state the scenarios in measurable form. Spec 001
states them for the tracer: saved tasks survive a reload, task additions appear in time,
concurrent additions and concurrent status changes end in a defined state, and each failure
shows a message.[^spec-001] See the [Success Criteria of spec 001](../../../specs/001-tasklists-tracer/spec.md).

The feature specs 002 to 006 have their own success criteria in their `spec.md` files. No
source in the repository describes one merged list of all quality scenarios.

Related sections: [introduction and goals](01-introduction-and-goals.md),
[cross-cutting concepts](08-cross-cutting-concepts.md).

# Quality scenario concepts

Each quality scenario has its own concept:

- [Accessibility](../quality/accessibility-wcag.md) - The UI meets the WCAG level that the Standards name, and the end-to-end tests run axe-core with zero violations.
- [API idle memory](../quality/idle-memory.md) - The API process stays within the idle memory budget of Principle VII after a fresh start.
- [API latency](../quality/api-latency.md) - The API answers a mixed read and write load within the latency budget of Principle VII on one virtual CPU.
- [API memory under load](../quality/load-memory.md) - The API process stays within the memory budget of Principle VII under the k6 load test.
- [API start to ready](../quality/start-ready.md) - The API becomes ready within the start budget of Principle VII after its process starts.
- [Database memory limit](../quality/database-memory.md) - The PostgreSQL container runs within the memory limit that Principle VII sets.
- [Dependency freshness](../quality/dependency-freshness.md) - Vulnerable dependencies get fixed within the time frames that `SECURITY.md` sets by severity.
- [Image size](../quality/image-size.md) - The API container image stays within the size budget that Principle VII sets.
- [Line coverage](../quality/line-coverage.md) - Line coverage of domain, features, and the workspace stays at or above the thresholds of Principle III.
- [Mutation score](../quality/mutation-score.md) - The mutation score of domain stays at or above the threshold of Principle III.
- [No performance regression](../quality/performance-regression.md) - A regression of a metric that `just perf` measures, against the main baseline, fails CI even when the value stays within its budget.
- [Security level and headers](../quality/security-asvs.md) - The system meets the OWASP ASVS level, limits the request body size, and sets the security headers that the Standards name.
- [UI initial JavaScript size](../quality/ui-javascript-size.md) - The initial JavaScript of the UI stays within the gzip size budget of Principle VII.
- [UI Lighthouse performance score](../quality/lighthouse-score.md) - The UI reaches the Lighthouse performance score that Principle VII sets.

[^constitution-vii]: Constitution, Principle VII (budget table)

[^constitution]: Constitution, Principles III and V and Standards

[^compare-budgets]: scripts/compare-budgets.sh

[^tasks-001]: Spec 001, tasks (open task T142)

[^justfile]: justfile

[^spec-001]: Spec 001, Success Criteria

[^security]: SECURITY.md

[^ci-doc]: AGENTS.md, CI
