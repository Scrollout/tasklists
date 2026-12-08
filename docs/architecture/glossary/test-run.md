---
type: Glossary Term
title: Test Run
description: "One invocation of the test runner over one or more test packages."
tags: [glossary]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:55:50Z" }
sources:
  - id: spec-004
    resource: ../../../specs/004-rust-test-hardening/spec.md#key-entities
    title: Spec 004, Key Entities
---

# Test Run

A test run is one invocation of the test runner over one or more test packages.[^spec-004] It starts and owns database containers.[^spec-004] It carries an in-progress mark from before its first database container until its process exits, including a kill.[^spec-004] A run with no mark has ended.[^spec-004]

Definition: [Spec 004, Key Entities](../../../specs/004-rust-test-hardening/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [004 Rust test hardening](../features/004-rust-test-hardening.md). Building block: [testkit](../building-blocks/testkit.md). Term: [Test Container](test-container.md).

[^spec-004]: Spec 004, Key Entities
