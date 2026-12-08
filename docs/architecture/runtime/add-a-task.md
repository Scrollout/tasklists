---
type: Runtime Scenario
title: Add a task to a list
description: The API stores a new task at the end of its list.
tags: ["06", "001"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:34Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification, User Story 1
  - id: list-page
    resource: ../../../ui/src/routes/lists/[listId]/+page.svelte
    title: List page
  - id: add-form
    resource: ../../../ui/src/lib/components/AddTaskForm.svelte
    title: AddTaskForm component
  - id: client
    resource: ../../../ui/src/lib/api/client.ts
    title: UI API client
  - id: tasks-route
    resource: ../../../crates/api/src/routes/tasks.rs
    title: Task routes
  - id: add-task
    resource: ../../../crates/features/src/add_task.rs
    title: add_task feature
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

# Add a task to a list

This scenario covers the second step of the tracer path of [feature 001](../features/001-tasklists-tracer.md).[^spec-001] The user adds a task and sees it at the end of the list.[^spec-001] It is part of the [runtime view](../sections/06-runtime-view.md). The request and the responses are defined in the [OpenAPI contract](../../../openapi/openapi.yaml).[^openapi]

# Steps

| Step | Where                                                                  | What happens                                                                                                                                                                                                                             |
| ---- | ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | [UI](../building-blocks/ui.md)                                         | The list page renders the add form under the task list.[^list-page]                                                                                                                                                                      |
| 2    | UI                                                                     | On submit, the form calls `addTask` with the list ID, the title, and an idempotency key.[^add-form][^client]                                                                                                                             |
| 3    | [API routes](../building-blocks/api/routes.md)                         | The `add` handler parses the list ID. It passes the title, key, and fingerprint to the `add_task` feature.[^tasks-route]                                                                                                                 |
| 4    | [Features](../building-blocks/features.md)                             | `add_task` checks the title and calls the repository port.[^add-task]                                                                                                                                                                    |
| 5    | [Repository](../building-blocks/repository/pg_task_list_repository.md) | One transaction claims the key and locks the list row. It rejects a missing list and a full list. Otherwise it inserts the task at the next position and raises the task count. It stores the response under the key and commits.[^repo] |
| 6    | API routes                                                             | The handler answers with the created task and a `Location` header.[^tasks-route]                                                                                                                                                         |
| 7    | UI                                                                     | The list page shows the returned task. A task with a version not newer than the shown one is ignored.[^list-page]                                                                                                                        |

# Failure paths

| Case                    | Result                                                       |
| ----------------------- | ------------------------------------------------------------ |
| The title is invalid    | A title problem. Nothing is stored.[^add-task][^tasks-route] |
| The list does not exist | The list-not-found problem.[^tasks-route]                    |
| The list is full        | The list-full problem.[^tasks-route]                         |
| The key is replayed     | The stored response returns.[^repo][^tasks-route]            |
| The database fails      | The storage problem.[^tasks-route]                           |

The row lock on the list serializes concurrent adds.[^research-001] Task positions stay unique, and the task limit cannot be raced.[^research-001] The decision is [research R2 of feature 001](../decisions/001-r2.md). The same key rule as in [create a list](create-a-list.md) applies. Users read the stored tasks again in [open a list](open-a-list.md). The [database](../building-blocks/database.md) holds the tasks.

[^spec-001]: Feature 001 specification, User Story 1

[^list-page]: List page

[^add-form]: AddTaskForm component

[^client]: UI API client

[^tasks-route]: Task routes

[^add-task]: add_task feature

[^repo]: PostgreSQL repository

[^research-001]: Feature 001 research

[^openapi]: OpenAPI contract
