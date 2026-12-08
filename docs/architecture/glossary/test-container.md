---
type: Glossary Term
title: Test Container
description: A database container that a test run starts and labels.
tags: [glossary]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:21Z" }
sources:
  - id: spec-004
    resource: ../../../specs/004-rust-test-hardening/spec.md#key-entities
    title: Spec 004, Key Entities
---

# Test Container

A test container is a database container that a test run starts.[^spec-004] It is labeled as a test container of its package and can be traced to its run.[^spec-004] The run records its name before it creates the container, and its ID when the engine returns one.[^spec-004]

Definition: [Spec 004, Key Entities](../../../specs/004-rust-test-hardening/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [004 Rust test hardening](../features/004-rust-test-hardening.md). Building block: [testkit](../building-blocks/testkit.md). Term: [Test Run](test-run.md).

[^spec-004]: Spec 004, Key Entities
