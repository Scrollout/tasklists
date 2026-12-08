---
type: Building Block
title: domain::time
description: Points in time, always in UTC.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/time.rs
    title: Source of the domain::time module
---

# domain::time

The module defines `Timestamp`, a wrapper of an offset date time.[^module] It offers checked addition, checked subtraction, a duration since an earlier point, and a Unix time in milliseconds.[^module] The project stores UTC and renders it in the locale of the user.[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). The `Clock` trait in [ports](ports.md) returns a `Timestamp`.[^module]

[^module]: Source of the domain::time module
