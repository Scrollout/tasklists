SELECT count(*) AS "count!"
FROM task_lists
WHERE id = any($1)
