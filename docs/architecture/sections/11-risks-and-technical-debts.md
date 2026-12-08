---
type: arc42 Section
title: Risks and Technical Debts
description: Known risks and technical debts of Tasklists with their effect and the file that records each one.
tags: ["11"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: trusted-list
    resource: ../../../proofs/trusted-list.md
    title: proofs/trusted-list.md
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (Phase 10)
  - id: security
    resource: ../../../SECURITY.md
    title: SECURITY.md
  - id: research-006
    resource: ../../../specs/006-arc42-okf-docs/research.md
    title: Spec 006, research R7 (graph view)
---

Each row names a risk or debt, its effect, and the file that records it. The files are the
source of truth. Check them for the current state.

## Risks and debts

| Risk or debt                                                         | Effect                                                                                                                                                                                                                | Source                                                                                                                        |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Rules not proved                                                     | The Verus proofs assume what the trusted list names: database locking, SQL and row mapping, the HTTP layer, the UI, library facts, and tool trust. A fault there is found by the covering tests only, not by a proof. | [Trusted list](../../../proofs/trusted-list.md)[^trusted-list]                                                                |
| TLS termination open (T142)                                          | No task terminates TLS in front of the API. The task is deferred to deployment.                                                                                                                                       | [Open task T142](../../../specs/001-tasklists-tracer/tasks.md)[^tasks-001]                                                    |
| CI budget baseline not confirmed end to end (T152)                   | The task waits for a repository remote. The budget comparison was verified locally only.                                                                                                                              | [Open task T152](../../../specs/001-tasklists-tracer/tasks.md)[^tasks-001]                                                    |
| Medium and low dependency findings not gated (T173)                  | Trivy in `just lint` fails on HIGH and CRITICAL only. Medium and low findings need a monthly review by hand.                                                                                                          | [Open task T173](../../../specs/001-tasklists-tracer/tasks.md) and [SECURITY.md](../../../SECURITY.md)[^tasks-001][^security] |
| Vulnerability reports go through one channel                         | Reports use GitHub private vulnerability reporting. The repository states no other channel.                                                                                                                           | [SECURITY.md](../../../SECURITY.md)[^security]                                                                                |
| Graph viewer loads scripts from a CDN without `integrity` attributes | A reader needs network access and trusts the CDN. The page is generated and not committed.                                                                                                                            | [Research R7](../../../specs/006-arc42-okf-docs/research.md)[^research-006]                                                   |

## Other open items

The deferred ASVS gaps of spec 001 sit in Phase 10 of its task list. Most of them are closed.
The open ones are in the table above.[^tasks-001]

No source in the repository describes a risk register with owners or likelihood ratings.

Related sections: [quality requirements](10-quality-requirements.md),
[architecture decisions](09-architecture-decisions.md),
[deployment view](07-deployment-view.md).

[^trusted-list]: proofs/trusted-list.md

[^tasks-001]: Spec 001, tasks (Phase 10)

[^security]: SECURITY.md

[^research-006]: Spec 006, research R7 (graph view)
