---
type: Building Block
title: domain::verus_specs
description: Spec-side statements for the Verus proofs, compiled only under the Verus run.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/verus_specs.rs
    title: Source of the domain::verus_specs module
---

# domain::verus_specs

The module holds spec constants and spec wrappers for the proofs.[^module] It is compiled only when `cfg(verus_only)` is set, which `cargo verus` sets, so builds never see it.[^module] Spec constants live here once, and a proof fails if they drift from the product constants.[^module] The values are in [the module source](../../../../crates/domain/src/verus_specs.rs).[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). It wraps types of [ids](ids.md), [time](time.md), [title](title.md), and [errors](errors.md).[^module] [Principle XI](../../principles/xi-proved-domain-code.md) and [Principle IX](../../principles/ix-single-source-of-truth.md) motivate it.[^module] The [task](task.md) and [task_list](task_list.md) modules use its constants.[^module]

[^module]: Source of the domain::verus_specs module
