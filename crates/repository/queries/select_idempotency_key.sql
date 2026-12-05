SELECT
    fingerprint,
    response_status,
    response_body::text AS "response_body!"
FROM idempotency_keys
WHERE key = $1
