---
type: Building Block
title: domain
description: Entities, value objects, invariants, and repository ports, pure and free of I/O.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: manifest
    resource: ../../../crates/domain/Cargo.toml
    title: Manifest of the domain crate
  - id: lib
    resource: ../../../crates/domain/src/lib.rs
    title: Source of the domain crate root
  - id: check-layers
    resource: ../../../scripts/check-layers.sh
    title: Layer check script
---

# domain

`domain` holds entities, value objects, invariants, and the ports that adapters implement.[^manifest] It is pure by design: no I/O, no async runtime, no framework, and no database crate.[^lib] The block belongs to the [building block view](../sections/05-building-block-view.md) and follows [Principle IV](../principles/iv-layered-architecture.md).

Proof code for the crate is described by [Principle XI](../principles/xi-proved-domain-code.md).[^manifest]

# Dependencies

- Depends on no other workspace crate in a normal build.[^manifest]
- Optionally depends on [verus-trusted](verus-trusted.md), through the `verus` feature only.[^manifest]
- Dev dependency: [testkit](testkit.md).[^manifest]
- `scripts/check-layers.sh` rejects `tokio`, `sqlx`, `axum`, and `proptest` as normal dependencies of `domain`.[^check-layers]

# Modules

- [domain::errors](domain/errors.md)
- [domain::ids](domain/ids.md)
- [domain::ports](domain/ports.md)
- [domain::task](domain/task.md)
- [domain::task_list](domain/task_list.md)
- [domain::time](domain/time.md)
- [domain::title](domain/title.md)
- [domain::verus_specs](domain/verus_specs.md)

The crate declares these modules.[^lib]

[^manifest]: Manifest of the domain crate

[^lib]: Source of the domain crate root

[^check-layers]: Layer check script
