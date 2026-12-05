-- Expiry sweep (research R3): $1 is the cutoff computed from the injected clock, $2 the batch
-- size. Uses the created_at index.
DELETE FROM idempotency_keys
WHERE key IN (
    SELECT expired.key
    FROM idempotency_keys AS expired
    WHERE expired.created_at < $1
    ORDER BY expired.created_at
    LIMIT $2
)
