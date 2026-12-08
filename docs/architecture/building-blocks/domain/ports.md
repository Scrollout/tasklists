---
type: Building Block
title: domain::ports
description: Traits that the domain needs from the outside world, implemented by adapters.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: module
    resource: ../../../../crates/domain/src/ports.rs
    title: Source of the domain::ports module
---

# domain::ports

The module defines the ports of the domain.[^module] The traits include `Clock`, `ListIdGenerator`, `TaskIdGenerator`, `ResponseEncoder`, and `TaskListRepository`.[^module] It also defines the request and outcome types that the repository trait exchanges.[^module] Adapters implement the ports in the `repository` and `api` crates, and test versions live in `testkit`.[^module]

It is part of [domain](../domain.md) and of the [building block view](../../sections/05-building-block-view.md). It uses [errors](errors.md), [ids](ids.md), [task](task.md), [task_list](task_list.md), [time](time.md), and [title](title.md).[^module] The adapters are the [repository](../repository.md) and [api](../api.md) blocks, and the test versions are in [testkit](../testkit.md).[^module]

[^module]: Source of the domain::ports module
