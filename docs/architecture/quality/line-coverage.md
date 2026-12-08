---
type: Quality Scenario
title: Line coverage
description: Line coverage of domain, features, and the workspace stays at or above the thresholds of Principle III.
tags: ["10", testing]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-iii
    resource: ../../../.specify/memory/constitution.md#iii-test-first-non-negotiable
    title: Constitution, Principle III
  - id: justfile
    resource: ../../../justfile
    title: justfile
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Spec 001, research R14
---

# Line coverage

Stimulus: CI runs the test recipe. Measure: line coverage of `domain` and `features`, and of the
workspace without `testkit`, against the thresholds in [Principle
III](../../../.specify/memory/constitution.md#iii-test-first-non-negotiable).[^constitution-iii] This scenario is part of the [quality
requirements](../sections/10-quality-requirements.md).

# Check

`just test` runs `cargo llvm-cov` and fails under the `coverage_core_min` and `coverage_all_min`
variables of the [justfile](../../../justfile).[^justfile] Research R14 maps each test level to the
layer it covers.[^research-001]

# Measured on

- Building blocks: [domain](../building-blocks/domain.md), [features](../building-blocks/features.md).
- Principle: [Principle III, test first](../principles/iii-test-first.md).
- Decisions: [001 R14, testing map](../decisions/001-r14.md),
  [stack: tests](../decisions/stack-tests.md).

[^constitution-iii]: Constitution, Principle III

[^justfile]: justfile

[^research-001]: Spec 001, research R14
