---
type: Risk
title: "Rules not proved: HTTP layer"
description: The proofs assume the HTTP layer maps results and guards static paths.
tags: ["11", "proofs"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:07Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
---

# Rules not proved: HTTP layer

Entries TL-5, TL-7, TL-14, and TL-15 assume the HTTP layer. It maps domain results to status codes. Entries cover stale answers, full-list answers, and the path guards for static files. The file [`trusted-list.md`](../../../proofs/trusted-list.md) records each entry with the reason it is not proved and the
tests that cover it.[^trusted-list] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

A fault here is found by the covering tests only, not by a proof.[^trusted-list]

# Concerns

- Building block: [api](../building-blocks/api.md).
- Elements: [routes](../building-blocks/api/routes.md), [static_files](../building-blocks/api/static_files.md).
- Features: [001, tracer](../features/001-tasklists-tracer.md), [005, Verus pilot](../features/005-verus-pilot.md).

[^trusted-list]: proofs/trusted-list.md
