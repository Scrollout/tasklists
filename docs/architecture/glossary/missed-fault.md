---
type: Glossary Term
title: Missed Fault
description: A product code change that a mutation run did not detect.
tags: [glossary]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:21Z" }
sources:
  - id: spec-004
    resource: ../../../specs/004-rust-test-hardening/spec.md#key-entities
    title: Spec 004, Key Entities
---

# Missed Fault

A missed fault is a change to product code that a mutation run did not detect.[^spec-004] It also counts if only a timeout detected it.[^spec-004] Spec 004 scopes the faults of one dated mutation run and covers them with new tests.[^spec-004]

Definition: [Spec 004, Key Entities](../../../specs/004-rust-test-hardening/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [004 Rust test hardening](../features/004-rust-test-hardening.md). Principle: [III Test-First](../principles/iii-test-first.md).

[^spec-004]: Spec 004, Key Entities
