---
type: Risk
title: "Rules not proved: UI"
description: The proofs assume that the browser shows the current status and the notices that the trusted list names.
tags: ["11", "proofs"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
---

# Rules not proved: UI

Entries TL-6 and TL-13 assume the UI behavior after a rejected status change and after a full list. The file [`trusted-list.md`](../../../proofs/trusted-list.md) records each entry with the reason it is not proved and the
tests that cover it.[^trusted-list] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

A fault here is found by the covering tests only, not by a proof.[^trusted-list]

# Concerns

- Building block: [ui](../building-blocks/ui.md).
- Feature: [001, tracer](../features/001-tasklists-tracer.md).

[^trusted-list]: proofs/trusted-list.md
