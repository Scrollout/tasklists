---
type: Risk
title: "Rules not proved: I/O and SQL"
description: The proofs assume that SQL row mapping, read order, and file system path rejection behave as the trusted list states.
tags: ["11", "proofs"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
---

# Rules not proved: I/O and SQL

Entries TL-3, TL-4, and TL-16 assume row mapping, read order, and the file system rejection of paths. The file [`trusted-list.md`](../../../proofs/trusted-list.md) records each entry with the reason it is not proved and the
tests that cover it.[^trusted-list] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

A fault here is found by the covering tests only, not by a proof.[^trusted-list]

# Concerns

- Building blocks: [repository](../building-blocks/repository.md), [api](../building-blocks/api.md).
- Elements: [rows](../building-blocks/repository/rows.md), [static_files](../building-blocks/api/static_files.md).
- Features: [001, tracer](../features/001-tasklists-tracer.md), [005, Verus pilot](../features/005-verus-pilot.md).

[^trusted-list]: proofs/trusted-list.md
