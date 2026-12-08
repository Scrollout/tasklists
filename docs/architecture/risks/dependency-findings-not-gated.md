---
type: Risk
title: Some dependency findings not gated (T173)
description: Medium and low dependency findings are not gated in CI, and open task T173 records the check as open.
tags: ["11"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T173)
  - id: security
    resource: ../../../SECURITY.md
    title: SECURITY.md
---

# Some dependency findings not gated (T173)

Open task T173 of spec 001 asks to check medium and low npm findings and dependency age against the
time frames of `SECURITY.md`.[^tasks-001] Trivy in `just lint` fails on HIGH and CRITICAL findings
only.[^security] This risk is part of the [risks and technical
debts](../sections/11-risks-and-technical-debts.md).

# Effect

Medium and low findings need a review by hand. [SECURITY.md](../../../SECURITY.md#how-the-frames-are-checked)
describes the monthly review.[^security] See [dependency freshness](../quality/dependency-freshness.md).

# Concerns

- Building block: [ui](../building-blocks/ui.md).

[^tasks-001]: Spec 001, tasks (open task T173)

[^security]: SECURITY.md
