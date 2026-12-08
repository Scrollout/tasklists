---
type: Feature
title: "002 Proved domain"
description: The feature proves the domain rules with Verus and adds a proof gate to CI.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: spec
    resource: ../../../specs/002-proved-domain/spec.md
    title: Specification of feature 002-proved-domain
---

# 002 Proved domain

This feature proves the domain rules of the tracer with Verus. It starts with the decision that rejects a stale status change. It re-checks a planted bug per rule in CI and lists what stays unproved with the tests that cover it.[^spec] The specification is [specs/002-proved-domain/spec.md](../../../specs/002-proved-domain/spec.md).

# Motivation

- [Principle XI](../principles/xi-proved-domain-code.md)
- [Principle V](../principles/v-formally-verified-domain.md)

The spec cites both.[^spec]

[^spec]: Specification of feature 002-proved-domain
