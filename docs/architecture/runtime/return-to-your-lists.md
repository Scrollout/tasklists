---
type: Runtime Scenario
title: Return to your lists
description: The browser remembers lists the user created or opened and shows them on the home page without any API call.
tags: ["06", "001"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification, User Story 3
  - id: your-lists
    resource: ../../../ui/src/lib/your-lists.ts
    title: Remembered lists module
  - id: your-lists-component
    resource: ../../../ui/src/lib/components/YourLists.svelte
    title: YourLists component
  - id: create-form
    resource: ../../../ui/src/lib/components/CreateListForm.svelte
    title: CreateListForm component
  - id: list-page
    resource: ../../../ui/src/routes/lists/[listId]/+page.svelte
    title: List page
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Feature 001 research
---

# Return to your lists

This scenario covers [User Story 3 of feature 001](../features/001-tasklists-tracer.md): the user returns to lists from the home page.[^spec-001] It is part of the [runtime view](../sections/06-runtime-view.md). Only the [UI](../building-blocks/ui.md) takes part. The list data never reaches the API.[^your-lists]

# Steps

| Step | Where | What happens                                                                                                                                                                                                     |
| ---- | ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | UI    | After a list is created or loaded, `rememberList` moves it to the front of the stored array with the current time.[^create-form][^list-page]                                                                     |
| 2    | UI    | `rememberList` first checks that the browser accepts a write. If storage is denied, nothing is written.[^your-lists]                                                                                             |
| 3    | UI    | The module keeps at most the allowed number of entries and drops the least recently used one.[^your-lists] The limit is defined in `MAX_REMEMBERED_LISTS` of [your-lists.ts](../../../ui/src/lib/your-lists.ts). |
| 4    | UI    | When the home page opens, `YourLists` calls `loadYourLists` once and shows one link per entry.[^your-lists-component]                                                                                            |
| 5    | UI    | Each link opens the list page, which loads the list as in [open a list](open-a-list.md).[^your-lists-component]                                                                                                  |

# Failure paths

| Case                                              | Result                                                                                         |
| ------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| The browser denies storage                        | `loadYourLists` returns nothing. The section is not shown.[^your-lists][^your-lists-component] |
| The stored value is not JSON or not an array      | The same: the section is not shown.[^your-lists]                                               |
| The stored array holds invalid entries or repeats | The module drops them and keeps the valid entries.[^your-lists]                                |

The storage choice follows [research R10 of feature 001](../decisions/001-r10.md).[^research-001] Two tabs that write in the same instant can lose one entry; the research accepts this.[^research-001] The generated-input tests of this path are in [remembered lists survive any stored data](remembered-lists-survive-any-stored-data.md).

[^spec-001]: Feature 001 specification, User Story 3

[^your-lists]: Remembered lists module

[^your-lists-component]: YourLists component

[^create-form]: CreateListForm component

[^list-page]: List page

[^research-001]: Feature 001 research
