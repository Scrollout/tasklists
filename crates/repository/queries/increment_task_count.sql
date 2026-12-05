UPDATE task_lists
SET task_count = task_count + 1
WHERE id = $1
