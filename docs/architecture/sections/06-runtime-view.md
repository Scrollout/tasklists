---
type: arc42 Section
title: 06 Runtime View
description: The main runtime scenarios of Tasklists, traced through the UI, API, features, and repository.
tags: ["06"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Spec 001, acceptance scenarios
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Spec 003, acceptance scenarios
  - id: api-app
    resource: ../../../crates/api/src/app.rs
    title: API router
  - id: api-routes
    resource: ../../../crates/api/src/routes
    title: API route handlers
  - id: ui-client
    resource: ../../../ui/src/lib/api/client.ts
    title: UI API client
  - id: api-extract
    resource: ../../../crates/api/src/extract.rs
    title: Request extractors of the api crate
  - id: features
    resource: ../../../crates/features/src
    title: Feature use cases
  - id: repository
    resource: ../../../crates/repository/src/pg_task_list_repository.rs
    title: PostgreSQL repository
  - id: sweeper
    resource: ../../../crates/repository/src/sweeper.rs
    title: Idempotency key sweeper
  - id: formal
    resource: ../../../formal
    title: TLA+ models
---

# Runtime View

Each scenario names the layers in order. Layers are described in the
[Building Block View](05-building-block-view.md).

# Create a list

Scenario: the user enters a title on the home page.[^spec-001]

1. The UI sends a create request with an `Idempotency-Key` header.[^ui-client] The `api` reads the
   header and rejects a request without a valid key.[^api-extract]
2. The `api` handler builds a `CreateList` command from the title, key, and request fingerprint.[^api-routes]
3. The `create_list` use case runs in `features`.[^features]
4. The `repository` stores the list and the key in one transaction.[^repository]
5. The handler answers `201` with a `Location` header. If the title is invalid, it answers a validation problem. If the key was used before, it replays the stored response.[^api-routes]
6. The UI opens the list's page at its own address.[^spec-001]

# Add a task

1. The UI sends the task title to the list's tasks route.[^api-app]
2. The `api` handler parses the list ID, then runs `add_task`.[^api-routes]
3. The `repository` locks the list row, adds the task, and stores the key in one transaction.[^repository]
4. Rejections are listed in the table below. A rejection stores nothing.[^repository]

| Outcome         | Result                              |
| --------------- | ----------------------------------- |
| Added           | `201` with a `Location` header      |
| Same key again  | The stored response is replayed     |
| List not found  | A `list-not-found` problem          |
| List full       | A `list-full` problem               |
| Key reused      | An `idempotency-key-reused` problem |
| Storage failure | A storage problem                   |

Source: `crates/api/src/routes/tasks.rs`.[^api-routes]

# Mark a task done or open

1. The UI sends the new status with the `If-Match` version it last loaded.[^api-routes]
2. The `api` handler reads both IDs and the `If-Match` version. A missing or bad value gives a problem.[^api-routes]
3. The `set_task_status` use case builds a status change and a write request.[^features]
4. The `repository` locks the task and compares the version.[^repository]
5. If the version is current: the task changes and the handler answers with the task.[^api-routes]
6. If another user changed the task first: a `task-changed` problem carries the current task. The UI shows it with a "changed by another user" notice.[^api-routes][^spec-001]

TLA+ models of this flow are in `formal/`.[^formal]

# Open a list

1. The UI requests the list by its address.[^api-app]
2. The `api` handler parses the ID and runs `get_list`.[^api-routes]
3. The handler answers the list with a strong `ETag` over the body. If the list does not exist, it answers `list-not-found`.[^api-routes]
4. If storage fails, the UI shows that loading failed and offers a retry.[^spec-001]

# Failed save in the UI

Scenario: any failed save shows the user a message from the message catalog. This includes a
save that gets no response. The entered text stays in the field and the user can submit
again.[^spec-003]

# Late responses in the UI

Scenario: the user opens one list, then another, before the first response arrives. The page
shows the list requested last, whatever the order of the responses.[^spec-003]

# Idempotency key expiry

A background task in the process deletes expired keys in batches.[^sweeper] The interval, the
retention time, and the batch size come from the typed `Config`, not from this section.[^sweeper]

# Runtime scenario concepts

Each runtime scenario has its own concept:

- [A failed save shows a message](../runtime/failed-save-shows-a-message.md) - A generated-input test sends any failed response to the UI failure code and checks that the user gets a message from the catalog.
- [Add a task to a list](../runtime/add-a-task.md) - A user adds a task on a list page, the API stores it at the end of the list, and the page shows it.
- [Create a list](../runtime/create-a-list.md) - A user enters a list title on the home page, the API stores the list, and the browser opens the new list page.
- [Forms and task status keep their rules](../runtime/form-and-status-sequences.md) - Model-based tests drive the title form and the task status control through generated action sequences and compare each step with a small model.
- [Late responses keep the right list](../runtime/late-responses-keep-the-right-list.md) - A scheduler test delivers list and task responses in every order and checks that the list page shows the last list asked for and each task once.
- [Mark a task done or open](../runtime/change-task-status.md) - A user changes the status of a task, the API applies the change only for the version the user saw, and the page shows the stored task.
- [Open or reload a list](../runtime/open-a-list.md) - A user opens a list address or reloads the page, the API returns the list with its tasks in order, and the page shows them.
- [Remembered lists survive any stored data](../runtime/remembered-lists-survive-any-stored-data.md) - A generated-input test writes any stored value to browser storage and checks that "Your lists" loads, updates, or hides itself without error.
- [Return to your lists](../runtime/return-to-your-lists.md) - The browser remembers lists the user created or opened and shows them on the home page without any API call.
- [Sweep expired idempotency keys](../runtime/sweep-idempotency-keys.md) - A background task in the API deletes idempotency keys that are older than the retention time, one batch at a time.

[^spec-001]: Spec 001, acceptance scenarios

[^spec-003]: Spec 003, acceptance scenarios

[^api-app]: API router

[^api-routes]: API route handlers

[^ui-client]: UI API client

[^api-extract]: Request extractors of the api crate

[^features]: Feature use cases

[^repository]: PostgreSQL repository

[^sweeper]: Idempotency key sweeper

[^formal]: TLA+ models
