---
type: Glossary Term
title: Task List
description: "A named collection of tasks with its own random, unguessable address."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md#key-entities
    title: Spec 001, Key Entities
---

# Task List

A task list is a named collection of tasks.[^spec-001] It has a title and its own random, unguessable address.[^spec-001] It holds a bounded number of tasks in the order stored.[^spec-001]

Definition: [Spec 001, Key Entities](../../../specs/001-tasklists-tracer/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [001 tasklists tracer](../features/001-tasklists-tracer.md). Code: [`task_list`](../building-blocks/domain/task_list.md). Terms: [Task](task.md), [Remembered List](remembered-list.md).

[^spec-001]: Spec 001, Key Entities
