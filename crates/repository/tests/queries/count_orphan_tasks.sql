SELECT count(*) AS "count!"
FROM tasks
WHERE NOT EXISTS (
    SELECT 1
    FROM task_lists
    WHERE task_lists.id = tasks.list_id
)
