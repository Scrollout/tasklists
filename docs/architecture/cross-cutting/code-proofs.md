---
type: Cross-cutting Concept
title: Code Proofs
description: Verus proves the domain rules, each proof rejects a planted bug, and a list names what the proofs do not cover.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-xi
    resource: ../../../.specify/memory/constitution.md#xi-proved-domain-code
    title: Constitution, Principle XI
  - id: proofs
    resource: ../../../proofs
    title: proofs/
  - id: proofs-readme
    resource: ../../../proofs/README.md
    title: proofs/README.md
---

# Code Proofs

Domain rules carry Verus `requires` and `ensures` statements. Each statement must be shown to reject at least one planted bug before its task is done.[^constitution-xi] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle XI](../principles/xi-proved-domain-code.md).

Verus proves the domain rules in `crates/domain` and the static-path rules of `crates/api`.[^proofs-readme] The `proofs/` folder lists what the proofs assume and do not prove, and holds the planted bugs.[^proofs] See [domain](../building-blocks/domain.md), [verus-trusted](../building-blocks/verus-trusted.md), [decision R1 of feature 002](../decisions/002-r1.md), and [stack decision code-proofs](../decisions/stack-code-proofs.md).

[^constitution-xi]: Constitution, Principle XI

[^proofs]: proofs/

[^proofs-readme]: proofs/README.md
