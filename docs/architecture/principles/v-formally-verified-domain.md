---
type: Constitution Principle
title: "V. Formally Verified Domain"
description: TLA+ models check domain state and concurrency in the design.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-v-formally-verified-domain
    resource: ../../../.specify/memory/constitution.md#v-formally-verified-domain
    title: Constitution, Principle V
---

# V. Formally Verified Domain

TLA+ models in `formal/` check domain state, transitions, and concurrency in the design. TLC runs on bounded constants in CI. Each safety invariant traces to a requirement and to a property test in Rust.[^constitution-v-formally-verified-domain] The full text is in [Constitution, Principle V](../../../.specify/memory/constitution.md#v-formally-verified-domain).

# Related

- [002 Proved domain](../features/002-proved-domain.md)
- [Stack: Formal methods](../decisions/stack-formal-methods.md)

[^constitution-v-formally-verified-domain]: Constitution, Principle V
