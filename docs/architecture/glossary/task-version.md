---
type: Glossary Term
title: Task Version
description: "A counter on a task that starts at the first version and rises with each accepted status change."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-002
    resource: ../../../specs/002-proved-domain/spec.md#key-entities
    title: Spec 002, Key Entities
---

# Task Version

The task version is a counter on a task.[^spec-002] A new task starts open at the first version, and each accepted status change adds one.[^spec-002] The counter stops at the largest value that storage holds.[^spec-002]

Definition: [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [002 proved domain](../features/002-proved-domain.md). Code: [`task`](../building-blocks/domain/task.md). Terms: [Task](task.md), [Proved Rule](proved-rule.md).

[^spec-002]: Spec 002, Key Entities
