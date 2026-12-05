-- Reads a task after a failed compare-and-set (research R4): stale or not found.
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
