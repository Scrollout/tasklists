-- Tasks (data-model.md, tasks). UNIQUE (list_id, position) serves the ordered list read and
-- backs invariant I3.
CREATE TABLE tasks (
    id uuid PRIMARY KEY,
    list_id uuid NOT NULL REFERENCES task_lists (id),
    position smallint NOT NULL CHECK (position BETWEEN 1 AND 100),
    title text NOT NULL CHECK (title <> ''),
    status text NOT NULL CHECK (status IN ('open', 'done')),
    version integer NOT NULL DEFAULT 1 CHECK (version >= 1),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    CONSTRAINT tasks_list_id_position_key UNIQUE (list_id, position)
);
