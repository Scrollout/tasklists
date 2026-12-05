-- Tasks (data-model.md, tasks). UNIQUE (list_id, position) serves the ordered list read and
-- backs invariant I3.
-- Fail fast instead of queueing behind other locks; LOCAL ends with this migration's transaction.
SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '60s';
CREATE TABLE tasks (
    id uuid PRIMARY KEY,
    list_id uuid NOT NULL REFERENCES task_lists (id),
    -- CHECK bounds it far below the smallint range.
    -- squawk-ignore prefer-bigint-over-smallint
    position smallint NOT NULL CHECK (position BETWEEN 1 AND 100),
    title text NOT NULL CHECK (title <> ''),
    status text NOT NULL CHECK (status IN ('open', 'done')),
    -- the domain caps Version at i32::MAX (openapi.yaml).
    -- squawk-ignore prefer-bigint-over-int
    version integer NOT NULL DEFAULT 1 CHECK (version >= 1),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    CONSTRAINT tasks_list_id_position_key UNIQUE (list_id, position)
);
