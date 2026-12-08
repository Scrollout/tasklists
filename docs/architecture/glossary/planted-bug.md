---
type: Glossary Term
title: Planted Bug
description: "A saved change that breaks one rule or boundary and that the proof check must reject."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-005
    resource: ../../../specs/005-verus-pilot/spec.md#key-entities
    title: Spec 005, Key Entities
  - id: spec-002
    resource: ../../../specs/002-proved-domain/spec.md#key-entities
    title: Spec 002, Key Entities
---

# Planted Bug

A planted bug is a saved change that breaks one rule or one boundary.[^spec-005] The proof check must reject it.[^spec-005] Spec 002 requires each proved rule to reject at least one planted bug.[^spec-002]

Definitions: [Spec 005, Key Entities](../../../specs/005-verus-pilot/spec.md#key-entities), [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Features: [002 proved domain](../features/002-proved-domain.md), [005 Verus pilot](../features/005-verus-pilot.md). Terms: [Proved Rule](proved-rule.md), [Proof Check (gate 10)](proof-check-gate-10.md).

[^spec-005]: Spec 005, Key Entities

[^spec-002]: Spec 002, Key Entities
