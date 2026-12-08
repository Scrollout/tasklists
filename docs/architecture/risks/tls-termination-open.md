---
type: Risk
title: TLS termination open (T142)
description: TLS termination in front of the API is not done, and open task T142 records it as deferred to deployment.
tags: ["11"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T142)
---

# TLS termination open (T142)

Open task T142 of spec 001 asks for TLS termination in front of every external-facing service.[^tasks-001]
The task is marked as deferred to deployment.[^tasks-001] This risk is part of the [risks and
technical debts](../sections/11-risks-and-technical-debts.md).

# Effect

The API has no TLS termination in this repository. The security scenario cites the gap
([security level and headers](../quality/security-asvs.md)).[^tasks-001]

# Concerns

- Building block: [api](../building-blocks/api.md).
- Feature: [001, tracer](../features/001-tasklists-tracer.md).

[^tasks-001]: Spec 001, tasks (open task T142)
