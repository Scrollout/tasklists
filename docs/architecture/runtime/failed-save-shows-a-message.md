---
type: Runtime Scenario
title: A failed save shows a message
description: A generated-input test sends any failed response to the UI failure code and checks that the user gets a message from the catalog.
tags: ["06", "003"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Feature 003 specification, User Story 1
  - id: research-003
    resource: ../../../specs/003-ui-property-tests/research.md
    title: Feature 003 research
  - id: property-test
    resource: ../../../ui/tests/failure.property.test.ts
    title: Failed-save property test
  - id: failure
    resource: ../../../ui/src/lib/failure.ts
    title: Write failure messages
  - id: client
    resource: ../../../ui/src/lib/api/client.ts
    title: UI API client
  - id: planted
    resource: ../../../ui/tests/planted
    title: Planted UI bugs
  - id: ci-agents
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI section
---

# A failed save shows a message

This scenario covers [User Story 1 of feature 003](../features/003-ui-property-tests.md). Every failed save on the paths in [create a list](create-a-list.md), [add a task](add-a-task.md), and [mark a task done or open](change-task-status.md) ends in one message.[^spec-003] It is part of the [runtime view](../sections/06-runtime-view.md). The scenario runs in the test tool chain, not in production.

# Steps

| Step | Where                          | What happens                                                                                                                                                       |
| ---- | ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1    | Test                           | `fast-check` generates a failed response: any status, any body, or no response at all. The test uses a fixed seed.[^property-test][^research-003]                  |
| 2    | Test                           | A stub of `fetch` returns the response to the real client function, for example `addTask`.[^property-test][^research-003]                                          |
| 3    | [UI](../building-blocks/ui.md) | The client turns the response into an `ApiResult`.[^client]                                                                                                        |
| 4    | UI                             | `writeFailureMessage` picks the message for the problem type, or the "saving failed" message for a timeout, a server error, or no response.[^failure]              |
| 5    | Test                           | The oracle builds the set of messages the catalog can produce for this input. The test checks that the message belongs to the set and is not empty.[^research-003] |

# Checks around the test

- A failure prints the seed and the shortest failing response, so the maintainer replays it.[^spec-003]
- Gates 2 and 3 of CI run the test. They also apply each planted bug of [`ui/tests/planted`](../../../ui/tests/planted) and expect a failure.[^ci-agents][^planted]
- The product changes that make this test pass are in [research R6 of feature 003](../decisions/003-r6.md). The test design is [research R5](../decisions/003-r5.md).[^research-003]

[^spec-003]: Feature 003 specification, User Story 1

[^research-003]: Feature 003 research

[^property-test]: Failed-save property test

[^failure]: Write failure messages

[^client]: UI API client

[^planted]: Planted UI bugs

[^ci-agents]: AGENTS.md, CI section
