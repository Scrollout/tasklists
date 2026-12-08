---
type: Feature
title: "004 Rust test hardening"
description: The feature hardens the Rust test harness and closes the gaps that mutation testing found.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: spec
    resource: ../../../specs/004-rust-test-hardening/spec.md
    title: Specification of feature 004-rust-test-hardening
  - id: plan
    resource: ../../../specs/004-rust-test-hardening/plan.md
    title: Plan of feature 004-rust-test-hardening
---

# 004 Rust test hardening

This feature makes each Rust test run remove its own database containers. It fixes a flaky repository test and closes test gaps that mutation testing found. It changes test code and harness only.[^spec] The specification is [specs/004-rust-test-hardening/spec.md](../../../specs/004-rust-test-hardening/spec.md).

# Motivation

- [Principle III](../principles/iii-test-first.md)
- [Principle IX](../principles/ix-single-source-of-truth.md)
- [Principle V](../principles/v-formally-verified-domain.md)

The plan cites them.[^plan]

[^spec]: Specification of feature 004-rust-test-hardening

[^plan]: Plan of feature 004-rust-test-hardening
