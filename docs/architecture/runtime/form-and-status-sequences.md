---
type: Runtime Scenario
title: Forms and task status keep their rules
description: Model-based tests compare the title form and the task status control with a small model.
tags: ["06", "003"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:34Z" }
sources:
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Feature 003 specification, User Story 4
  - id: research-003
    resource: ../../../specs/003-ui-property-tests/research.md
    title: Feature 003 research
  - id: form-test
    resource: ../../../ui/tests/TitleForm.model.test.ts
    title: TitleForm model test
  - id: task-test
    resource: ../../../ui/tests/TaskItem.model.test.ts
    title: TaskItem model test
  - id: submission
    resource: ../../../ui/src/lib/submission.ts
    title: Submission key tracker
  - id: task-item
    resource: ../../../ui/src/lib/components/TaskItem.svelte
    title: TaskItem component
  - id: title-form
    resource: ../../../ui/src/lib/components/TitleForm.svelte
    title: TitleForm component
---

# Forms and task status keep their rules

This scenario covers [User Story 4 of feature 003](../features/003-ui-property-tests.md). It tests the components of these scenarios over any sequence of actions.[^spec-003] The scenarios are [create a list](create-a-list.md), [add a task](add-a-task.md), and [mark a task done or open](change-task-status.md).[^spec-003] It is part of the [runtime view](../sections/06-runtime-view.md). The scenario runs in the test tool chain, not in production.

# Steps

| Step | Where                          | What happens                                                                                                                                                                                                                   |
| ---- | ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1    | Test                           | `fc.commands` generates a sequence. For the form the commands are typing, submitting, and settling a save as saved, rejected, failed, or lost.[^research-003][^form-test]                                                      |
| 2    | [UI](../building-blocks/ui.md) | The form sends a save through a stub. The `Submission` tracker gives a new key for new text.[^title-form][^submission] After a failure, it gives the same key for the same text.[^title-form][^submission]                     |
| 3    | UI                             | The status control sends a change with the shown version. After a failure, it keeps the change for a retry.[^task-item] The exception is a task-not-found answer, or a task-changed answer without a current task.[^task-item] |
| 4    | Test                           | After every step, the test compares the component with the model.[^form-test][^task-test] It compares field text, saving state, last key, and task status and version.[^form-test][^task-test]                                 |

The model-based design is [research R8 of feature 003](../decisions/003-r8.md).[^research-003]

[^spec-003]: Feature 003 specification, User Story 4

[^research-003]: Feature 003 research

[^form-test]: TitleForm model test

[^task-test]: TaskItem model test

[^submission]: Submission key tracker

[^task-item]: TaskItem component

[^title-form]: TitleForm component
