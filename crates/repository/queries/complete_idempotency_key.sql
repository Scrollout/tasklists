UPDATE idempotency_keys
SET
    response_status = $2,
    response_body = $3::text::jsonb
WHERE key = $1
