-- Writes the task after the proved status change (002 research R3). The caller holds the row lock
-- from `lock_task_for_status.sql` and has already decided that the change is not stale, so there
-- is no version predicate: $3 is the new status, $4 the next version from `Task::change_status`.
UPDATE tasks
SET
    status = $3,
    version = $4,
    updated_at = $5
WHERE
    id = $1
    AND list_id = $2
RETURNING
    id,
    list_id,
    position,
    title,
    status,
    version,
    created_at,
    updated_at
