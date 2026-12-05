SELECT position AS "position!"
FROM tasks
WHERE list_id = $1
ORDER BY position
