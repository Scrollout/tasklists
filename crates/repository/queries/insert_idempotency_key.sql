-- Claim a key as the first statement of a write transaction. A concurrent claim of the same
-- key waits here until the other transaction commits or rolls back (research R3).
-- The response is filled in by complete_idempotency_key.sql before commit.
INSERT INTO idempotency_keys (key, fingerprint, response_status, response_body, created_at)
VALUES ($1, $2, 0, 'null', $3)
ON CONFLICT (key) DO NOTHING
