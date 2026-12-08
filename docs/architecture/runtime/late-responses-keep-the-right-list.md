---
type: Runtime Scenario
title: Late responses keep the right list
description: A scheduler test checks the page after responses arrive in any order.
tags: ["06", "003"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:34Z" }
sources:
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Feature 003 specification, User Story 3
  - id: research-003
    resource: ../../../specs/003-ui-property-tests/research.md
    title: Feature 003 research
  - id: scheduler-test
    resource: ../../../ui/tests/ListPage.scheduler.test.ts
    title: List page scheduler test
  - id: list-page
    resource: ../../../ui/src/routes/lists/[listId]/+page.svelte
    title: List page
---

# Late responses keep the right list

This scenario covers [User Story 3 of feature 003](../features/003-ui-property-tests.md). It tests the list page of [open a list](open-a-list.md) when responses arrive late or out of order.[^spec-003] It is part of the [runtime view](../sections/06-runtime-view.md). The scenario runs in the test tool chain, not in production.

# Steps

| Step | Where                          | What happens                                                                                                                                                                                        |
| ---- | ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | Test                           | `fc.scheduler()` wraps each stubbed `fetch` reply. The test drives navigation through a reactive stand-in for the page state.[^research-003][^scheduler-test]                                       |
| 2    | [UI](../building-blocks/ui.md) | The page starts a load for list A, then one for list B. It counts loads and drops the answer of an earlier load.[^list-page]                                                                        |
| 3    | Test                           | The scheduler releases the replies in a generated order.[^research-003]                                                                                                                             |
| 4    | UI                             | A task returned while no list is shown waits for the next load. The load keeps the newer version of each task. A version that is not newer than the shown one is ignored.[^list-page]               |
| 5    | Test                           | After the run the test checks the page.[^spec-003][^scheduler-test] The page shows the list asked for last, and each task once, in stored order, at its newest version.[^spec-003][^scheduler-test] |

For story 3 number 3 the test uses an in-memory API of two lists. It advances versions and answers a stale version with the task-changed problem, as in [mark a task done or open](change-task-status.md).[^research-003] The design is [research R7 of feature 003](../decisions/003-r7.md).

[^spec-003]: Feature 003 specification, User Story 3

[^research-003]: Feature 003 research

[^scheduler-test]: List page scheduler test

[^list-page]: List page
