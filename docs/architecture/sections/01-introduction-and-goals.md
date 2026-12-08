---
type: arc42 Section
title: 01 Introduction and Goals
description: Purpose, scope, quality goals, and stakeholders of Tasklists.
tags: ["01"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:47:48Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification
  - id: spec-002
    resource: ../../../specs/002-proved-domain/spec.md
    title: Feature 002 specification
  - id: constitution-ii
    resource: ../../../.specify/memory/constitution.md#ii-traceable-requirements
    title: Constitution, Principle II
  - id: constitution-iii
    resource: ../../../.specify/memory/constitution.md#iii-test-first-non-negotiable
    title: Constitution, Principle III
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
---

# Purpose and scope

Tasklists is a demo system for task lists.[^spec-001]
A user creates a task list, adds a task to it, and sees the task after a page reload.[^spec-001]
A user can mark a task as done or open.[^spec-001]
A user can return to the lists that this browser created or opened.[^spec-001]
Users share a list by its address. Only people with the link can open a list.[^spec-001]

Out of scope: editing, reordering, deleting, user accounts, and sign-in.[^spec-001]

# Quality goals

| Goal                   | Meaning                                                                                                                                                                     | Source        | Scenarios                                          |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- | -------------------------------------------------- |
| Traceable requirements | Each requirement and each fault on the first path has a test.[^constitution-ii]                                                                                             | Principle II  | [Quality requirements](10-quality-requirements.md) |
| Test-first delivery    | Tests fail before the code that makes them pass.[^constitution-iii]                                                                                                         | Principle III | [Quality requirements](10-quality-requirements.md) |
| Resource efficiency    | Measured budgets are release gates in CI.[^constitution-vii]                                                                                                                | Principle VII | [Quality requirements](10-quality-requirements.md) |
| Security               | The system meets the OWASP ASVS level that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) name.[^constitution-standards] | Standards     | [Quality requirements](10-quality-requirements.md) |
| Accessibility          | The UI meets the WCAG level that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) name.[^constitution-standards]           | Standards     | [Quality requirements](10-quality-requirements.md) |

The budget values are in [the budget table](../../../.specify/memory/constitution.md#vii-resource-efficiency).

# Stakeholders

| Role       | Expectation                                                                                                         | Source      |
| ---------- | ------------------------------------------------------------------------------------------------------------------- | ----------- |
| User       | Create lists, add tasks, and see them again after reload, without accounts.[^spec-001]                              | Feature 001 |
| Maintainer | Reviews and merges changes. Relies on a machine-checked proof of the domain rules, not on sampled tests.[^spec-002] | Feature 002 |

No source in the repository describes other stakeholders, such as operators or an owner organization.

# Feature concepts

Each feature has its own concept:

- [001 Tasklists tracer](../features/001-tasklists-tracer.md) - The tracer feature delivers list creation, task creation, status changes, and recent lists end to end.
- [002 Proved domain](../features/002-proved-domain.md) - The feature proves the domain rules with Verus and adds a proof gate to CI.
- [003 UI property tests](../features/003-ui-property-tests.md) - The feature adds property-based, model-based, and scheduler tests to the UI.
- [004 Rust test hardening](../features/004-rust-test-hardening.md) - The feature hardens the Rust test harness and closes the gaps that mutation testing found.
- [005 Verus pilot](../features/005-verus-pilot.md) - The feature proves the static-file path rules of the API with Verus.
- [006 arc42 OKF docs](../features/006-arc42-okf-docs.md) - The feature documents the architecture as an arc42 OKF bundle with a knowledge graph.

[^spec-001]: Feature 001 specification

[^spec-002]: Feature 002 specification

[^constitution-ii]: Constitution, Principle II

[^constitution-iii]: Constitution, Principle III

[^constitution-vii]: Constitution, Principle VII

[^constitution-standards]: Constitution, Technology Stack and Engineering Standards
