---
type: Cross-cutting Concept
title: Accessibility
description: The UI meets a WCAG level, and Playwright E2E tests check it with axe-core.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: ui-package
    resource: ../../../ui/package.json
    title: UI package manifest
---

# Accessibility

The UI meets the WCAG level that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) name. Playwright E2E tests run `axe-core`, and the Standards set the result they must reach.[^constitution-standards] The UI package depends on the Playwright integration of `axe-core`.[^ui-package] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md).

See [ui](../building-blocks/ui.md). The stack row for tests is in [stack decision tests](../decisions/stack-tests.md). The decisions for the UI are in [decision R9 of feature 001](../decisions/001-r9.md).

[^constitution-standards]: Constitution, Technology Stack and Engineering Standards

[^ui-package]: UI package manifest
