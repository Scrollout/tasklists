---
type: Feature
title: "003 UI property tests"
description: The feature adds property-based, model-based, and scheduler tests to the UI.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: spec
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Specification of feature 003-ui-property-tests
---

# 003 UI property tests

This feature adds generated-input tests to the UI. They cover failed saves, remembered lists, out-of-order responses, and form and status behavior over action sequences.[^spec] The specification is [specs/003-ui-property-tests/spec.md](../../../specs/003-ui-property-tests/spec.md).

# Motivation

- [Principle III](../principles/iii-test-first.md)
- [Principle IX](../principles/ix-single-source-of-truth.md)
- [Principle V](../principles/v-formally-verified-domain.md)

The spec cites all three.[^spec]

[^spec]: Specification of feature 003-ui-property-tests
