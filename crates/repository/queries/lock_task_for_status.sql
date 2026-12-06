-- Locks one task and reads it for a status change (002 research R3): the proved rule
-- `Task::change_status` decides on this read, and the row lock keeps other writers of the task
-- waiting until this transaction ends (trusted-list TL-1).
SELECT
    id,
    list_id,
    position,
    title,
    status,
    version,
    created_at,
    updated_at
FROM tasks
WHERE
    id = $1
    AND list_id = $2
FOR UPDATE
