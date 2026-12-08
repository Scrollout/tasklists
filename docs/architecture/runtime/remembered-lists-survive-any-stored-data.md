---
type: Runtime Scenario
title: Remembered lists survive any stored data
description: A generated-input test checks that "Your lists" survives any stored value.
tags: ["06", "003"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:34Z" }
sources:
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Feature 003 specification, User Story 2
  - id: research-003
    resource: ../../../specs/003-ui-property-tests/research.md
    title: Feature 003 research
  - id: property-test
    resource: ../../../ui/tests/your-lists.property.test.ts
    title: Remembered lists property test
  - id: your-lists
    resource: ../../../ui/src/lib/your-lists.ts
    title: Remembered lists module
---

# Remembered lists survive any stored data

This scenario covers [User Story 2 of feature 003](../features/003-ui-property-tests.md). It tests the browser-only path of [return to your lists](return-to-your-lists.md) with any value found in storage.[^spec-003] The test checks that "Your lists" loads, updates, or hides itself without error.[^spec-003] It is part of the [runtime view](../sections/06-runtime-view.md). The scenario runs in the test tool chain, not in production.

# Steps

| Step | Where                          | What happens                                                                                                                                                                                        |
| ---- | ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | Test                           | `fast-check` generates a stored text, or a mix of valid and invalid entries.[^property-test] It also generates a storage that fails at a generated call.[^property-test]                            |
| 2    | Test                           | The test writes the value to an in-memory storage.[^property-test]                                                                                                                                  |
| 3    | [UI](../building-blocks/ui.md) | `loadYourLists` parses the value. It drops invalid entries and repeats, and returns nothing for text that is not a JSON array.[^your-lists]                                                         |
| 4    | UI                             | `rememberList` handles a created or opened list.[^your-lists] It puts the list first and keeps at most the allowed number of entries.[^your-lists] It writes nothing if storage fails.[^your-lists] |
| 5    | Test                           | After each step, the test checks the result against the rules of the module.[^property-test][^spec-003] Examples are no repeated list and no throw.[^property-test][^spec-003]                      |

The tests use synchronous model runs of `fast-check`, as [research R8 of feature 003](../decisions/003-r8.md) records.[^research-003]

[^spec-003]: Feature 003 specification, User Story 2

[^research-003]: Feature 003 research

[^property-test]: Remembered lists property test

[^your-lists]: Remembered lists module
