---
type: Cross-cutting Concept
title: Time
description: Timestamps are stored in UTC and rendered in the locale of the user.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: time-rs
    resource: ../../../crates/domain/src/time.rs
    title: crates/domain/src/time.rs
---

# Time

Timestamps are stored in UTC as `timestamptz`. The UI renders them in the locale of the user.[^constitution-standards] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md).

The `time` module of `domain` holds a UTC point in time. An injected clock produces it.[^time-rs] See [time](../building-blocks/domain/time.md) and [ports](../building-blocks/domain/ports.md). The database stores the value.[^constitution-standards] See [database](../building-blocks/database.md).

No source in the repository describes a research decision for the time rule.

[^constitution-standards]: Constitution, Technology Stack and Engineering Standards

[^time-rs]: crates/domain/src/time.rs
