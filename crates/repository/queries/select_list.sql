SELECT
    id,
    title,
    created_at
FROM task_lists
WHERE id = $1
