-- Dev profile only (constitution Principle IX): demo lists for manual testing.
-- Never part of migrations; never copied into the runtime image.
BEGIN;

INSERT INTO task_lists (id, title, task_count, created_at)
VALUES
    ('8d0c6f6e-3c5b-4c0e-9a51-0f0f6b1d2a01', 'Groceries', 3, '2026-01-01T09:00:00Z'),
    ('b7a1e2d4-5f6a-4b8c-9d0e-1f2a3b4c5d02', 'Weekend chores', 2, '2026-01-01T09:05:00Z')
ON CONFLICT (id) DO NOTHING;

INSERT INTO
    tasks (
        id, list_id, position, title, status, version, created_at, updated_at
    )
VALUES
    (
        '019b7a00-0000-7000-8000-000000000001', '8d0c6f6e-3c5b-4c0e-9a51-0f0f6b1d2a01',
        1, 'Buy milk', 'open', 1, '2026-01-01T09:01:00Z', '2026-01-01T09:01:00Z'
    ),
    (
        '019b7a00-0000-7000-8000-000000000002', '8d0c6f6e-3c5b-4c0e-9a51-0f0f6b1d2a01',
        2, 'Buy bread', 'done', 2, '2026-01-01T09:02:00Z', '2026-01-01T09:10:00Z'
    ),
    (
        '019b7a00-0000-7000-8000-000000000003', '8d0c6f6e-3c5b-4c0e-9a51-0f0f6b1d2a01',
        3, 'Buy apples 🍎', 'open', 1, '2026-01-01T09:03:00Z', '2026-01-01T09:03:00Z'
    ),
    (
        '019b7a00-0000-7000-8000-000000000004', 'b7a1e2d4-5f6a-4b8c-9d0e-1f2a3b4c5d02',
        1, 'Mow the lawn', 'open', 1, '2026-01-01T09:06:00Z', '2026-01-01T09:06:00Z'
    ),
    (
        '019b7a00-0000-7000-8000-000000000005', 'b7a1e2d4-5f6a-4b8c-9d0e-1f2a3b4c5d02',
        2, 'Clean the garage', 'open', 1, '2026-01-01T09:07:00Z', '2026-01-01T09:07:00Z'
    )
ON CONFLICT (id) DO NOTHING;

COMMIT;
