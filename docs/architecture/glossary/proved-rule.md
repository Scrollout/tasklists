---
type: Glossary Term
title: Proved Rule
description: "A precise statement of one domain rule, attached to the code that keeps it."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-002
    resource: ../../../specs/002-proved-domain/spec.md#key-entities
    title: Spec 002, Key Entities
---

# Proved Rule

A proved rule is a precise statement of one domain rule.[^spec-002] It is attached to the code that must keep the rule.[^spec-002] It names its requirement and at least one planted bug that it rejects.[^spec-002]

Definition: [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [002 proved domain](../features/002-proved-domain.md). Principle: [XI Proved Domain Code](../principles/xi-proved-domain-code.md). Code: [`verus_specs`](../building-blocks/domain/verus_specs.md). Terms: [Planted Bug](planted-bug.md), [Proof Check (gate 10)](proof-check-gate-10.md).

[^spec-002]: Spec 002, Key Entities
