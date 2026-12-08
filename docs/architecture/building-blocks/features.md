---
type: Building Block
title: features
description: Tasklists use cases, one module per vertical slice, depending on the domain only.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: manifest
    resource: ../../../crates/features/Cargo.toml
    title: Manifest of the features crate
  - id: lib
    resource: ../../../crates/features/src/lib.rs
    title: Source of the features crate root
  - id: check-layers
    resource: ../../../scripts/check-layers.sh
    title: Layer check script
---

# features

`features` holds the use cases.[^manifest] Each module is one vertical slice with its command or query, handler, and errors.[^lib] The slices are `add_task`, `create_list`, `get_list`, and `set_task_status`.[^lib] The block belongs to the [building block view](../sections/05-building-block-view.md) and follows [Principle IV](../principles/iv-layered-architecture.md).

# Dependencies

- Depends on [domain](domain.md).[^manifest]
- Dev dependency: [testkit](testkit.md).[^manifest]
- `scripts/check-layers.sh` rejects `repository` and `api` as dependencies of `features`.[^check-layers]

No source in the repository describes level 2 concepts for `features`.

[^manifest]: Manifest of the features crate

[^lib]: Source of the features crate root

[^check-layers]: Layer check script
