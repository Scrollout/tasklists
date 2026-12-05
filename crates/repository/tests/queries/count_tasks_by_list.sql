SELECT count(*) AS "count!"
FROM tasks
WHERE list_id = $1
