---
type: Risk
title: CI budget baseline not confirmed (T152)
description: The CI budget baseline was verified locally only, and open task T152 waits for a repository remote.
tags: ["11"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T152)
---

# CI budget baseline not confirmed (T152)

Open task T152 of spec 001 asks to confirm the CI budget baseline end to end once the repository has a
remote.[^tasks-001] The task records that task T118 was verified locally only.[^tasks-001] This risk
is part of the [risks and technical debts](../sections/11-risks-and-technical-debts.md).

# Effect

The comparison against the `main` baseline has no end-to-end confirmation on CI. See [no performance
regression](../quality/performance-regression.md).[^tasks-001]

# Concerns

- Building block: [image](../building-blocks/image.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).

[^tasks-001]: Spec 001, tasks (open task T152)
