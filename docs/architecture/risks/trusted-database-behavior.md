---
type: Risk
title: "Rules not proved: database behavior"
description: The proofs assume PostgreSQL row locks order concurrent status changes and adds.
tags: ["11", "proofs"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:07Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
---

# Rules not proved: database behavior

Entries TL-1 and TL-2 assume the database behavior for concurrent status changes and concurrent adds. PostgreSQL row locks order them. The file [`trusted-list.md`](../../../proofs/trusted-list.md) records each entry with the reason it is not proved and the
tests that cover it.[^trusted-list] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

A fault here is found by the covering tests only, not by a proof.[^trusted-list]

# Concerns

- Building blocks: [repository](../building-blocks/repository.md), [database](../building-blocks/database.md).
- Element: [pg_task_list_repository](../building-blocks/repository/pg_task_list_repository.md).
- Proof pilot: [feature 002, proved domain](../features/002-proved-domain.md).

[^trusted-list]: proofs/trusted-list.md
