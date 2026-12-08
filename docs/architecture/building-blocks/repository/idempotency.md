---
type: Building Block
title: repository::idempotency
description: Claims, replays, and completes idempotency keys inside the write transaction.
tags: ["05", repository]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:38Z" }
sources:
  - id: idempotency
    resource: ../../../../crates/repository/src/idempotency.rs
    title: Module idempotency
  - id: research-r3
    resource: ../../../../specs/001-tasklists-tracer/research.md#r3-duplicate-submissions-fr-015
    title: Research 001 R3, Duplicate submissions
---

# repository::idempotency

The module claims a key as the first statement of each write transaction. A concurrent claim of the same key waits on the unique index until the other transaction ends.[^idempotency] A claim ends in one of three results.[^idempotency] The key is new, a replay of the stored response, or reused for a different request.[^idempotency] The module compares a SHA-256 fingerprint of the request.[^idempotency] Only successful responses are stored. A rejected or failed request rolls back, key row included.[^idempotency] The SQL lives in the `queries` folder of the crate.[^idempotency]

The module is crate-private. It is part of the [repository building block](../repository.md) and belongs to the [building block view](../../sections/05-building-block-view.md). It follows the [duplicate submissions decision](../../decisions/001-r3.md).[^research-r3]

# Uses

- [`domain::ports`](../domain/ports.md) for `WriteRequest`, `RequestFingerprint`, and `StoredResponse`.[^idempotency]
- [`domain::ids`](../domain/ids.md) for `IdempotencyKey`.[^idempotency]

# Used by

[`repository::pg_task_list_repository`](pg_task_list_repository.md) claims and completes keys.[^idempotency] [`repository::sweeper`](sweeper.md) deletes expired keys.

[^idempotency]: Module idempotency

[^research-r3]: Research 001 R3, Duplicate submissions
