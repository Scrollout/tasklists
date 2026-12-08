---
type: Cross-cutting Concept
title: Security
description: The project meets an OWASP ASVS level, limits request bodies, sets security headers, and keeps secrets out of the repository.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: constitution-ix
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: app
    resource: ../../../crates/api/src/app.rs
    title: crates/api/src/app.rs
---

# Security

The project meets the OWASP ASVS level that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) name. It limits the request body size and sets security headers.[^constitution-standards] The `app` module sets the headers and the body limit layer.[^app] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md). See [app](../building-blocks/api/app.md).

Secrets never appear in the repository. `gitleaks` runs in `just lint` and in the pre-commit hook.[^constitution-ix] This follows [Principle IX](../principles/ix-single-source-of-truth.md). Containers run non-root, with a read-only root filesystem and no capabilities.[^constitution-viii] This follows [Principle VIII](../principles/viii-container-native-operations.md). See [image](../building-blocks/image.md).

The research of feature 001 records the UI architecture, which sets the content security policy of the UI.[^app] See [decision R9 of feature 001](../decisions/001-r9.md).

[^constitution-standards]: Constitution, Technology Stack and Engineering Standards

[^constitution-ix]: Constitution, Principle IX

[^constitution-viii]: Constitution, Principle VIII

[^app]: crates/api/src/app.rs
