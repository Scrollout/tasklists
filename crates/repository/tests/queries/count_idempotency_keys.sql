SELECT count(*) AS "count!"
FROM idempotency_keys
WHERE key = any($1)
