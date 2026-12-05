-- Task lists (data-model.md, task_lists). Title length rules live only in the domain.
-- Fail fast instead of queueing behind other locks; LOCAL ends with this migration's transaction.
SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '60s';
CREATE TABLE task_lists (
    id uuid PRIMARY KEY,
    title text NOT NULL CHECK (title <> ''),
    -- CHECK bounds it far below the smallint range.
    -- squawk-ignore prefer-bigint-over-smallint
    task_count smallint NOT NULL DEFAULT 0 CHECK (task_count BETWEEN 0 AND 100),
    created_at timestamptz NOT NULL
);
