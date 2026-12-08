---
type: Constitution Principle
title: "III. Test-First"
description: Tests come first, each layer has its own test level, and tests are deterministic.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-iii-test-first
    resource: ../../../.specify/memory/constitution.md#iii-test-first-non-negotiable
    title: Constitution, Principle III
---

# III. Test-First

Tests fail before the code that satisfies them exists. Each layer has its own test level, and each acceptance scenario maps to an automated test. Tests are deterministic, and the principle sets coverage and mutation-score thresholds.[^constitution-iii-test-first] The full text is in [Constitution, Principle III](../../../.specify/memory/constitution.md#iii-test-first-non-negotiable).

# Related

- [10 Quality Requirements](../sections/10-quality-requirements.md)
- [003 UI property tests](../features/003-ui-property-tests.md)
- [004 Rust test hardening](../features/004-rust-test-hardening.md)

[^constitution-iii-test-first]: Constitution, Principle III
