---
type: Glossary Term
title: Task
description: "One item in exactly one task list, with a title, a status, and a position."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md#key-entities
    title: Spec 001, Key Entities
---

# Task

A task is one item in exactly one task list.[^spec-001] It has a title, a status that is open or done, and a position that follows the stored order.[^spec-001] A new task is open, and its status can switch between open and done any number of times.[^spec-001]

Definition: [Spec 001, Key Entities](../../../specs/001-tasklists-tracer/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [001 tasklists tracer](../features/001-tasklists-tracer.md). Code: [`task`](../building-blocks/domain/task.md). Terms: [Task List](task-list.md), [Task Version](task-version.md).

[^spec-001]: Spec 001, Key Entities
