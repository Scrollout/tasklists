---
type: Quality Scenario
title: Dependency freshness
description: Vulnerable dependencies get fixed within the time frames that `SECURITY.md` sets by severity.
tags: ["10", security]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: security
    resource: ../../../SECURITY.md
    title: SECURITY.md
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T173)
---

# Dependency freshness

Stimulus: an advisory is published for a dependency. Measure: the days until the fix, against the
[time frames by severity](../../../SECURITY.md#dependency-time-frames).[^security] This scenario is
part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

`just lint` runs `cargo deny check` and Trivy on `ui/package-lock.json`. Trivy fails on HIGH
and CRITICAL findings only.[^security] Open task T173 covers the other findings
([risk](../risks/dependency-findings-not-gated.md)).[^tasks-001]

# Measured on

- Building blocks: [ui](../building-blocks/ui.md), [image](../building-blocks/image.md).
- Decisions: [stack: image checks](../decisions/stack-image-checks.md).

[^security]: SECURITY.md

[^tasks-001]: Spec 001, tasks (open task T173)
