---
type: Building Block
title: testkit
description: Test support only, with builders, generators, a fixed clock, and sequential IDs.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: manifest
    resource: ../../../crates/testkit/Cargo.toml
    title: Manifest of the testkit crate
  - id: lib
    resource: ../../../crates/testkit/src/lib.rs
    title: Source of the testkit crate root
  - id: check-layers
    resource: ../../../scripts/check-layers.sh
    title: Layer check script
---

# testkit

`testkit` offers builders, `proptest` generators, a fixed clock, and repeatable ID generators to every layer.[^lib] It is not a layer and never a normal dependency.[^lib] Principles [III](../principles/iii-test-first.md) and [IX](../principles/ix-single-source-of-truth.md) motivate it.[^lib] The block belongs to the [building block view](../sections/05-building-block-view.md).

The optional `containers` feature adds test-container cleanup from [feature 004](../features/004-rust-test-hardening.md). Only the dev dependencies of `api` and `repository` enable it.[^manifest]

# Dependencies

- Depends on [domain](domain.md).[^manifest]
- `scripts/check-layers.sh` rejects `testkit` as a normal dependency of the backend crates.[^check-layers]

[^manifest]: Manifest of the testkit crate

[^lib]: Source of the testkit crate root

[^check-layers]: Layer check script
