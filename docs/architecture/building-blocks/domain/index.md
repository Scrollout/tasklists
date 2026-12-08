# Building Block

* [domain::errors](errors.md) - Error types shared across the domain and its ports.
* [domain::ids](ids.md) - Identifier types for lists, tasks, and idempotency keys.
* [domain::ports](ports.md) - Traits that the domain needs from the outside world, implemented by adapters.
* [domain::task](task.md) - A task, one item in exactly one task list, with its status, version, and position.
* [domain::task_list](task_list.md) - The task list aggregate, which owns its tasks and enforces list-level rules.
* [domain::time](time.md) - Points in time, always in UTC.
* [domain::title](title.md) - List and task titles, trimmed and counted in grapheme clusters.
* [domain::verus_specs](verus_specs.md) - Spec-side statements for the Verus proofs, compiled only under the Verus run.
