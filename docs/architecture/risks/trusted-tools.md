---
type: Risk
title: "Rules not proved: tool trust"
description: The proofs assume that Verus, Z3, and the `vstd` library check proofs correctly, and the trusted list records this as not proved.
tags: ["11", "proofs"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
---

# Rules not proved: tool trust

Entry TL-9 assumes that Verus, Z3, and `vstd` are correct. The planted bugs of `scripts/check-planted-bugs.sh` cover it. The file [`trusted-list.md`](../../../proofs/trusted-list.md) records each entry with the reason it is not proved and the
tests that cover it.[^trusted-list] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

A fault here is found by the covering tests only, not by a proof.[^trusted-list]

# Concerns

- Building block: [verus-trusted](../building-blocks/verus-trusted.md).
- Principle: [Principle XI, proved domain code](../principles/xi-proved-domain-code.md).
- Feature: [005, Verus pilot](../features/005-verus-pilot.md).

[^trusted-list]: proofs/trusted-list.md
