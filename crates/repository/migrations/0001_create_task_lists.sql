-- Task lists (data-model.md, task_lists). Title length rules live only in the domain.
CREATE TABLE task_lists (
    id uuid PRIMARY KEY,
    title text NOT NULL CHECK (title <> ''),
    task_count smallint NOT NULL DEFAULT 0 CHECK (task_count BETWEEN 0 AND 100),
    created_at timestamptz NOT NULL
);
