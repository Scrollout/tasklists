-- A committed key row for the vanishing-row test: $1 is the key.
INSERT INTO idempotency_keys (key, fingerprint, response_status, response_body, created_at)
VALUES ($1, '\x00', 201, 'null', now());
