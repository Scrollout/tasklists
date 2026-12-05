-- Idempotency keys (data-model.md, idempotency_keys; research R3). Only successful responses
-- are stored; a rejected or failed request rolls back its key row.
-- Fail fast instead of queueing behind other locks; LOCAL ends with this migration's transaction.
SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '60s';
CREATE TABLE idempotency_keys (
    key uuid PRIMARY KEY,
    fingerprint bytea NOT NULL,
    -- HTTP status codes fit in smallint.
    -- squawk-ignore prefer-bigint-over-smallint
    response_status smallint NOT NULL,
    response_body jsonb NOT NULL,
    created_at timestamptz NOT NULL
);

CREATE INDEX idempotency_keys_created_at_idx ON idempotency_keys (created_at);
