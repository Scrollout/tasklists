# Building Block

* [repository::idempotency](idempotency.md) - Claims, replays, and completes idempotency keys inside the write transaction.
* [repository::pg_task_list_repository](pg_task_list_repository.md) - The task list repository port on PostgreSQL, with one transaction per use case.
* [repository::rows](rows.md) - Conversions between stored database rows and domain types.
* [repository::sweeper](sweeper.md) - Expiry sweep that deletes idempotency keys older than the retention time, in batches, on a schedule.
