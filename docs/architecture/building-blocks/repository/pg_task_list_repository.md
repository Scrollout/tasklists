---
type: Building Block
title: repository::pg_task_list_repository
description: The task list repository port on PostgreSQL, with one transaction per use case.
tags: ["05", repository]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:00Z" }
sources:
  - id: pg-repo
    resource: ../../../../crates/repository/src/pg_task_list_repository.rs
    title: Module pg_task_list_repository
  - id: research-r2
    resource: ../../../../specs/001-tasklists-tracer/research.md#r2-task-order-and-the-100-task-limit-under-concurrency-fr-010-fr-016-fr-023
    title: Research 001 R2, Task order and the task limit under concurrency
  - id: research-r8
    resource: ../../../../specs/001-tasklists-tracer/research.md#r8-storage-failures-fr-013-fr-014-fr-019
    title: Research 001 R8, Storage failures
---

# repository::pg_task_list_repository

`PgTaskListRepository` implements the `TaskListRepository` port. It shares the pool and is cheap to clone.[^pg-repo] Each use case runs in one transaction.[^pg-repo]

Adding a task locks the list row, checks the domain rule, inserts the task, and increments the task count. Concurrent adds to one list run one after another.[^pg-repo] Changing a status locks the task row and lets the domain code decide whether the change is stale.[^pg-repo] Storage locks, reads, and writes. It does not decide.[^pg-repo] Any database error maps to `StorageUnavailable`.[^pg-repo]

The module is part of the [repository building block](../repository.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [task order and limit decision](../../decisions/001-r2.md) and the [storage failures decision](../../decisions/001-r8.md).[^research-r2][^research-r8]

# Uses

- [`repository::idempotency`](idempotency.md) to claim and complete keys.[^pg-repo]
- [`repository::rows`](rows.md) to decode rows.[^pg-repo]
- [`domain::ports`](../domain/ports.md), [`domain::task_list`](../domain/task_list.md), and [`domain::errors`](../domain/errors.md) for the port, the aggregate, and `StorageUnavailable`.[^pg-repo]

[^pg-repo]: Module pg_task_list_repository

[^research-r2]: Research 001 R2, Task order and the task limit under concurrency

[^research-r8]: Research 001 R8, Storage failures
