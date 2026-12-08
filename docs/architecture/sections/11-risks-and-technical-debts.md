---
type: arc42 Section
title: 11 Risks and Technical Debts
description: Known risks and technical debts of Tasklists, each with its effect and source.
tags: ["11"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:30Z" }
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
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: justfile
    resource: ../../../justfile
    title: justfile, recipes image-check and perf-measure
  - id: research-006
    resource: ../../../specs/006-arc42-okf-docs/research.md
    title: Spec 006, research R7 (graph view)
---

Each row names a risk or debt, its effect, and the file that records it. The files are the
source of truth. Check them for the current state.

# Risks and debts

| Risk or debt                                                         | Effect                                                                                                                                                                                                                          | Source                                                                                                                                                |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rules not proved                                                     | The Verus proofs assume what the trusted list names. These are database locking, SQL and row mapping, the HTTP layer, the UI, library facts, and tool trust. A fault there is found by the covering tests only, not by a proof. | [Trusted list](../../../proofs/trusted-list.md)[^trusted-list]                                                                                        |
| TLS termination open (T142)                                          | TLS termination in front of the API is not done. Open task T142 covers it and is deferred to deployment.                                                                                                                        | [Open task T142](../../../specs/001-tasklists-tracer/tasks.md)[^tasks-001]                                                                            |
| CI budget baseline not confirmed end to end (T152)                   | The task waits for a repository remote. The budget comparison was verified locally only.                                                                                                                                        | [Open task T152](../../../specs/001-tasklists-tracer/tasks.md)[^tasks-001]                                                                            |
| Some dependency findings not gated (T173)                            | `just lint` gates only some Trivy severities. The other findings need a review by hand, as [How the frames are checked](../../../SECURITY.md#how-the-frames-are-checked) states.                                                | [Open task T173](../../../specs/001-tasklists-tracer/tasks.md) and [SECURITY.md](../../../SECURITY.md)[^tasks-001][^security]                         |
| Graph viewer loads scripts from a CDN without `integrity` attributes | A reader needs network access and trusts the CDN. The page is generated and not committed.                                                                                                                                      | [Research R7](../../../specs/006-arc42-okf-docs/research.md)[^research-006]                                                                           |
| Image size not compared with `main`                                  | Principle VII asks CI to fail on a regression against `main`. The `perf` summary does not hold the image size. A size regression within budget passes CI.                                                                       | [Principle VII](../../../.specify/memory/constitution.md#vii-resource-efficiency) and the [justfile](../../../justfile)[^constitution-vii][^justfile] |

# Other open items

The deferred ASVS gaps of spec 001 sit in Phase 10 of its task list. Most of them are closed.
The open ones are in the table above.[^tasks-001]

No source in the repository describes a risk register with owners or likelihood ratings.

Related sections: [quality requirements](10-quality-requirements.md),
[architecture decisions](09-architecture-decisions.md),
[deployment view](07-deployment-view.md).

# Risk concepts

Each risk has its own concept:

- [CI budget baseline not confirmed (T152)](../risks/ci-baseline-unconfirmed.md) - Open task T152 waits for a repository remote to confirm the CI baseline.
- [Graph viewer loads CDN scripts without integrity](../risks/graph-viewer-cdn.md) - The graph viewer page loads two CDN scripts without integrity attributes.
- [Image size not compared with main](../risks/image-size-not-compared.md) - The perf gate does not compare the API image size with main.
- [Rules not proved: database behavior](../risks/trusted-database-behavior.md) - The proofs assume PostgreSQL row locks order concurrent status changes and adds.
- [Rules not proved: HTTP layer](../risks/trusted-http-layer.md) - The proofs assume the HTTP layer maps results and guards static paths.
- [Rules not proved: I/O and SQL](../risks/trusted-io-and-sql.md) - The proofs assume SQL row mapping, read order, and path rejection are correct.
- [Rules not proved: library facts and trusted code](../risks/trusted-library-and-code.md) - The proofs assume library facts and trusted code with no Verus statement.
- [Rules not proved: tool trust](../risks/trusted-tools.md) - The proofs assume that Verus, Z3, and `vstd` check proofs correctly.
- [Rules not proved: UI](../risks/trusted-ui.md) - The proofs assume the browser shows the current status and notices.
- [Some dependency findings not gated (T173)](../risks/dependency-findings-not-gated.md) - Medium and low dependency findings are not gated in CI.
- [TLS termination open (T142)](../risks/tls-termination-open.md) - TLS termination in front of the API is deferred to deployment.

[^trusted-list]: proofs/trusted-list.md

[^tasks-001]: Spec 001, tasks (Phase 10)

[^security]: SECURITY.md

[^constitution-vii]: Constitution, Principle VII

[^justfile]: justfile, recipes image-check and perf-measure

[^research-006]: Spec 006, research R7 (graph view)
