---
type: Runtime Scenario
title: Create a list
description: The API stores a new list, and the browser opens its page.
tags: ["06", "001"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:34Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification, User Story 1
  - id: home-page
    resource: ../../../ui/src/routes/+page.svelte
    title: Home page
  - id: create-form
    resource: ../../../ui/src/lib/components/CreateListForm.svelte
    title: CreateListForm component
  - id: title-form
    resource: ../../../ui/src/lib/components/TitleForm.svelte
    title: TitleForm component
  - id: client
    resource: ../../../ui/src/lib/api/client.ts
    title: UI API client
  - id: lists-route
    resource: ../../../crates/api/src/routes/lists.rs
    title: List routes
  - id: create-list
    resource: ../../../crates/features/src/create_list.rs
    title: create_list feature
  - id: repo
    resource: ../../../crates/repository/src/pg_task_list_repository.rs
    title: PostgreSQL repository
  - id: openapi
    resource: ../../../openapi/openapi.yaml
    title: OpenAPI contract
---

# Create a list

This scenario covers the first step of the tracer path of [feature 001](../features/001-tasklists-tracer.md).[^spec-001] The user creates a list with a title and lands on its page.[^spec-001] It is part of the [runtime view](../sections/06-runtime-view.md). The request and the responses are defined in the [OpenAPI contract](../../../openapi/openapi.yaml).[^openapi]

# Steps

| Step | Where                                                                  | What happens                                                                                                                                                                              |
| ---- | ---------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | [UI](../building-blocks/ui.md)                                         | The home page shows the create form.[^home-page] The form counts graphemes against the field limit.[^title-form]                                                                          |
| 2    | UI                                                                     | On submit, the form takes the idempotency key of its `Submission` for the entered text and calls `createList`.[^title-form]                                                               |
| 3    | UI                                                                     | `createList` sends the title and the `Idempotency-Key` header to the API.[^client]                                                                                                        |
| 4    | [API routes](../building-blocks/api/routes.md)                         | The `create` handler passes the title, key, and request fingerprint to the `create_list` feature.[^lists-route]                                                                           |
| 5    | [Features](../building-blocks/features.md)                             | `create_list` parses the title.[^create-list] A rejected title stops here.[^create-list] It makes a list with a new ID and the current time, and calls the repository port.[^create-list] |
| 6    | [Repository](../building-blocks/repository/pg_task_list_repository.md) | One transaction claims the idempotency key, inserts the list, stores the encoded response under the key, and commits.[^repo]                                                              |
| 7    | API routes                                                             | The handler answers with the created list and a `Location` header.[^lists-route]                                                                                                          |
| 8    | UI                                                                     | On success the form remembers the list in the browser and hands it on. The home page then navigates to the list page.[^create-form][^home-page]                                           |

# Failure paths

| Case                                          | Result                                                                                                                        |
| --------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| The title is empty or too long                | The feature returns a title error and the route maps it to a problem response. Nothing is stored.[^create-list][^lists-route] |
| The same key arrives with the same request    | The repository returns the stored response and the route replays it.[^repo][^lists-route]                                     |
| The same key arrives with a different request | The route returns the key-reused problem.[^lists-route]                                                                       |
| The database fails                            | The route returns the storage problem. The form shows a failure message and keeps the text.[^lists-route][^title-form]        |

The [database](../building-blocks/database.md) holds the list. The message for each failed save is the subject of [failed saves show a message](failed-save-shows-a-message.md). Duplicate submissions follow [research R3 of feature 001](../decisions/001-r3.md): the key row and the change share one transaction.[^repo]

[^spec-001]: Feature 001 specification, User Story 1

[^home-page]: Home page

[^create-form]: CreateListForm component

[^title-form]: TitleForm component

[^client]: UI API client

[^lists-route]: List routes

[^create-list]: create_list feature

[^repo]: PostgreSQL repository

[^openapi]: OpenAPI contract
