-- Compare-and-set on the task version (research R4, invariant I7): $3 is the version the client
-- loaded, $5 the next version from the domain (`Version::next`). No row → stale or not found.
UPDATE tasks
SET
    status = $4,
    version = $5,
    updated_at = $6
WHERE
    id = $1
    AND list_id = $2
    AND version = $3
RETURNING
    id,
    list_id,
    position,
    title,
    status,
    version,
    created_at,
    updated_at
