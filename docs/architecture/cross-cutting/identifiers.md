---
type: Cross-cutting Concept
title: Identifiers
description: The domain generates IDs through an injected generator, with UUIDv7 by default and UUIDv4 for access secrets.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: ids
    resource: ../../../crates/domain/src/ids.rs
    title: crates/domain/src/ids.rs
---

# Identifiers

The domain generates IDs through an injected generator. The default is UUIDv7.[^constitution-standards] An ID that acts as an access secret uses UUIDv4 from the OS random source.[^constitution-standards] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md).

The `ids` module defines the list ID as a UUIDv4 address and the task ID as a UUIDv7.[^ids] See [ids](../building-blocks/domain/ids.md) and [ports](../building-blocks/domain/ports.md). The research of feature 001 records the list address format. See [decision R1 of feature 001](../decisions/001-r1.md).

[^constitution-standards]: Constitution, Technology Stack and Engineering Standards

[^ids]: crates/domain/src/ids.rs
