SELECT id
FROM task_lists
WHERE id = any($1)
