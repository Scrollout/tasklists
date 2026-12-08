---
type: Quality Scenario
title: Accessibility
description: The UI meets the WCAG level that the Standards name, and the end-to-end tests run axe-core with zero violations.
tags: ["10", accessibility]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Standards (Accessibility)
  - id: a11y-helper
    resource: ../../../ui/e2e/helpers/a11y.ts
    title: ui/e2e/helpers/a11y.ts
  - id: justfile
    resource: ../../../justfile
    title: justfile
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Spec 001, research R9 and R14
---

# Accessibility

Stimulus: the Playwright end-to-end tests load a page of the UI. Measure: the `axe-core` result
for the WCAG level in the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).[^constitution-standards]
This scenario is part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

The helper [`a11y.ts`](../../../ui/e2e/helpers/a11y.ts) fails a test on any `axe-core`
violation.[^a11y-helper] `just e2e` runs the tests as CI gate 8.[^justfile] Research R9 lists the
accessibility choices of the UI, and R14 lists the end-to-end level.[^research-001]

# Measured on

- Building block: [ui](../building-blocks/ui.md).
- Decisions: [001 R9, UI architecture](../decisions/001-r9.md),
  [001 R14, testing map](../decisions/001-r14.md),
  [stack: tests](../decisions/stack-tests.md).

[^constitution-standards]: Constitution, Standards (Accessibility)

[^a11y-helper]: ui/e2e/helpers/a11y.ts

[^justfile]: justfile

[^research-001]: Spec 001, research R9 and R14
