---
type: Risk
title: "Rules not proved: library facts and trusted code"
description: The proofs assume library facts and trusted code that carry no Verus statement, and the trusted list records them as not proved.
tags: ["11", "proofs"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
---

# Rules not proved: library facts and trusted code

Entries TL-8, TL-10, TL-11, and TL-12 assume a standard-library fact and four pieces of trusted code in `verus-trusted` and `domain`. The file [`trusted-list.md`](../../../proofs/trusted-list.md) records each entry with the reason it is not proved and the
tests that cover it.[^trusted-list] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

A fault here is found by the covering tests only, not by a proof.[^trusted-list]

# Concerns

- Building blocks: [verus-trusted](../building-blocks/verus-trusted.md), [domain](../building-blocks/domain.md).
- Elements: [verus_specs](../building-blocks/domain/verus_specs.md), [task_list](../building-blocks/domain/task_list.md).
- Principle: [Principle XI, proved domain code](../principles/xi-proved-domain-code.md).

[^trusted-list]: proofs/trusted-list.md
