---
type: Glossary Term
title: Trusted-list entry
description: "One assumption that the proofs rely on and do not prove."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-002
    resource: ../../../specs/002-proved-domain/spec.md#key-entities
    title: Spec 002, Key Entities
  - id: spec-005
    resource: ../../../specs/005-verus-pilot/spec.md#key-entities
    title: Spec 005, Key Entities
---

# Trusted-list entry

A trusted-list entry is one assumption that the proofs rely on and do not prove.[^spec-002] It states why the assumption is not proved and which test covers it.[^spec-002] Spec 005 extends the list with an entry for the API proofs.[^spec-005]

Definitions: [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md#key-entities), [Spec 005, Key Entities](../../../specs/005-verus-pilot/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Features: [002 proved domain](../features/002-proved-domain.md), [005 Verus pilot](../features/005-verus-pilot.md). Building block: [verus-trusted](../building-blocks/verus-trusted.md). Term: [Proved Rule](proved-rule.md).

[^spec-002]: Spec 002, Key Entities

[^spec-005]: Spec 005, Key Entities
