---
type: Runtime Scenario
title: Mark a task done or open
description: A user changes the status of a task, the API applies the change only for the version the user saw, and the page shows the stored task.
tags: ["06", "001"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification, User Story 2
  - id: task-item
    resource: ../../../ui/src/lib/components/TaskItem.svelte
    title: TaskItem component
  - id: client
    resource: ../../../ui/src/lib/api/client.ts
    title: UI API client
  - id: tasks-route
    resource: ../../../crates/api/src/routes/tasks.rs
    title: Task routes
  - id: extract
    resource: ../../../crates/api/src/extract.rs
    title: Request extractors
  - id: set-status
    resource: ../../../crates/features/src/set_task_status.rs
    title: set_task_status feature
  - id: repo
    resource: ../../../crates/repository/src/pg_task_list_repository.rs
    title: PostgreSQL repository
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Feature 001 research
  - id: openapi
    resource: ../../../openapi/openapi.yaml
    title: OpenAPI contract
---

# Mark a task done or open

This scenario covers [User Story 2 of feature 001](../features/001-tasklists-tracer.md): the user marks a task done or open, and a change by another user is not overwritten.[^spec-001] It is part of the [runtime view](../sections/06-runtime-view.md). The request and the responses are defined in the [OpenAPI contract](../../../openapi/openapi.yaml).[^openapi]

# Steps

| Step | Where                                                                  | What happens                                                                                                                                                                                    |
| ---- | ---------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | [UI](../building-blocks/ui.md)                                         | The user clicks the checkbox of a task. The checkbox changes only when the server confirms. A click during a save does nothing.[^task-item]                                                     |
| 2    | UI                                                                     | `setTaskStatus` sends the new status, the idempotency key of this change, and the task version in the `If-Match` header.[^task-item][^client]                                                   |
| 3    | [API routes](../building-blocks/api/routes.md)                         | The `set_status` handler parses both IDs, reads the `If-Match` version, and passes the command to the `set_task_status` feature.[^tasks-route][^extract]                                        |
| 4    | [Features](../building-blocks/features.md)                             | `set_task_status` builds the change and the write request, and calls the repository port.[^set-status]                                                                                          |
| 5    | [Repository](../building-blocks/repository/pg_task_list_repository.md) | One transaction claims the key and locks the task row. The domain rule `change_status` checks the version. If it passes, the adapter updates the task, stores the response, and commits.[^repo] |
| 6    | API routes                                                             | The handler answers with the changed task.[^tasks-route]                                                                                                                                        |
| 7    | UI                                                                     | The page shows the returned task in place, with its new status and version.[^task-item]                                                                                                         |

# Failure paths

| Case                                | Result                                                                                                                                                                                        |
| ----------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Another user changed the task first | The repository returns the current task. The route answers with the task-changed problem and the current task. The UI shows the current status and a notice.[^repo][^tasks-route][^task-item] |
| The task does not exist             | The task-not-found problem. The UI shows a message and offers no retry.[^tasks-route][^task-item]                                                                                             |
| The database fails                  | The storage problem. The task keeps its status and the UI offers "try again", which resends the same change with the same key.[^tasks-route][^task-item]                                      |
| The key is replayed                 | The stored response returns.[^repo][^tasks-route]                                                                                                                                             |

The version check is optimistic concurrency per task, as [research R4 of feature 001](../decisions/001-r4.md) records.[^research-001] The proved rule in [domain task](../building-blocks/domain/task.md) decides the version check; the adapter reads and writes around it.[^repo] The [database](../building-blocks/database.md) holds the task.

[^spec-001]: Feature 001 specification, User Story 2

[^task-item]: TaskItem component

[^client]: UI API client

[^tasks-route]: Task routes

[^extract]: Request extractors

[^set-status]: set_task_status feature

[^repo]: PostgreSQL repository

[^research-001]: Feature 001 research

[^openapi]: OpenAPI contract
