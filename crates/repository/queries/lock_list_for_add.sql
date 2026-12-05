-- Serializes adds to one list (research R2, invariant I6).
SELECT task_count
FROM task_lists
WHERE id = $1
FOR UPDATE
