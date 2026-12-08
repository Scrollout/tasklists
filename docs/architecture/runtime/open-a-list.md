---
type: Runtime Scenario
title: Open or reload a list
description: A user opens a list address or reloads the page, the API returns the list with its tasks in order, and the page shows them.
tags: ["06", "001"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification, User Story 1
  - id: list-page
    resource: ../../../ui/src/routes/lists/[listId]/+page.svelte
    title: List page
  - id: your-lists
    resource: ../../../ui/src/lib/your-lists.ts
    title: Remembered lists module
  - id: lists-route
    resource: ../../../crates/api/src/routes/lists.rs
    title: List routes
  - id: get-list
    resource: ../../../crates/features/src/get_list.rs
    title: get_list feature
  - id: repo
    resource: ../../../crates/repository/src/pg_task_list_repository.rs
    title: PostgreSQL repository
  - id: static-files
    resource: ../../../crates/api/src/app.rs
    title: Router composition
  - id: openapi
    resource: ../../../openapi/openapi.yaml
    title: OpenAPI contract
---

# Open or reload a list

This scenario covers the last step of the tracer path of [feature 001](../features/001-tasklists-tracer.md): after a reload, the user still sees the list and its tasks.[^spec-001] It is part of the [runtime view](../sections/06-runtime-view.md). The request and the responses are defined in the [OpenAPI contract](../../../openapi/openapi.yaml).[^openapi]

# Steps

| Step | Where                                                                  | What happens                                                                                                                       |
| ---- | ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 1    | [API static files](../building-blocks/api/static_files.md)             | The API serves the built UI for a path that no API route or health route owns.[^static-files]                                      |
| 2    | [UI](../building-blocks/ui.md)                                         | The list page starts a load with the ID from the address. It counts loads, so an answer of an earlier load is dropped.[^list-page] |
| 3    | [API routes](../building-blocks/api/routes.md)                         | The `get` handler parses the list ID and calls the `get_list` feature.[^lists-route]                                               |
| 4    | [Features](../building-blocks/features.md)                             | `get_list` asks the repository port for the list and maps a missing list to the not-found error.[^get-list]                        |
| 5    | [Repository](../building-blocks/repository/pg_task_list_repository.md) | The adapter reads the list with its tasks.[^repo]                                                                                  |
| 6    | API routes                                                             | The handler answers with the list and a strong `ETag` over the body.[^lists-route]                                                 |
| 7    | UI                                                                     | The page remembers the list in the browser, sorts the tasks by position, and shows them.[^list-page]                               |

# Failure paths

| Case                                              | Result                                                                                                                    |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| The address is no list ID, or no list has this ID | The route returns a problem and the page shows the not-found view with a link to create a list.[^lists-route][^list-page] |
| The database fails                                | The route returns the storage problem. The page shows a load failure and a "try again" button.[^lists-route][^list-page]  |

The list is remembered in the browser as in [return to your lists](return-to-your-lists.md).[^your-lists] Late answers of overlapping loads are the subject of [late responses keep the right list](late-responses-keep-the-right-list.md). The [database](../building-blocks/database.md) holds the data.

[^spec-001]: Feature 001 specification, User Story 1

[^list-page]: List page

[^your-lists]: Remembered lists module

[^lists-route]: List routes

[^get-list]: get_list feature

[^repo]: PostgreSQL repository

[^static-files]: Router composition

[^openapi]: OpenAPI contract
