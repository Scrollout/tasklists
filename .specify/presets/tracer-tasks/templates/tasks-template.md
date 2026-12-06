---

## Tracer Tasks

<!--
  ============================================================================
  Added by the tracer-tasks preset ("Tracer Bullets", The Pragmatic Programmer,
  Topic 12).

  For the generated tasks.md, these rules REPLACE four parts of this template:
  - "Within Each User Story" (tests, then models, services, endpoints): order
    each story by scenario slices instead, as below; write a "Within Each Slice
    or Increment" section in its place
  - Every statement that Foundational blocks the user stories (the Phase 2
    "CRITICAL" line, its Checkpoint text, "Phase Dependencies", "User Story
    Dependencies", "Implementation Strategy"): Setup and Foundational hold only
    what the first slice needs; move everything else (e.g. a migration, rate
    limiting) into the first slice or increment whose scenario needs it
  - The "### Tests for User Story N" and "### Implementation for User Story N"
    subheadings: use "### Slice: <scenario>" and "### Increment: <scenarios>"
  - "Parallel Example": show [P] tasks inside one slice or increment
  Everything else in this template stays: task format, IDs, story labels, [P],
  phase headings, **Checkpoint** lines, the final phase.

  From this section, copy only the tasks and the "### Slice:" and "### Increment:"
  subheadings into tasks.md; keep the stock Goal, Independent Test and
  **Checkpoint** lines of each story. DO NOT keep this section, its Purpose
  lines, or its example.

  Start each end-to-end run task with "**End to end**:" exactly: it runs the
  feature's outermost tests against the composed system (e.g. a UI flow, an API
  call, a CLI run, a CI recipe). A checker (check-tracer-tasks.sh) finds slices
  by these subheadings and that lead-in.
  ============================================================================
-->

**Purpose**: Keep every story end to end from its first slice. Build one scenario through every
layer first, then grow scenario by scenario, never layer by layer.

- **Slice**: the P1 story phase opens with `### Slice: <scenario>`: the thinnest path for one
  acceptance scenario through every layer (e.g. UI form → API → domain → storage → page after
  reload). If the feature only extends an existing path: name that path and the scenario this
  feature adds to it; its existing end-to-end test is the slice's end-to-end test, and the
  failing test first sits at the layer this feature changes
- **Increment**: every other group, including the first group of P2 and later stories, is
  `### Increment: <scenarios>`: one or a few acceptance scenarios, each through every layer
  it touches
- **Order inside a slice or increment**: the failing tests first (its end-to-end test
  included), then the code in each layer, then the `**End to end**:` task last
- **Faults**: invalid input, a failed read or write, and a conflicting request are scenarios
  like any other; put each in an increment of its story (P1 includes its error handling)
- **Short runway**: Setup and Foundational stay small, so the first `**End to end**:` task
  comes early (checker default: within the first 25 tasks)

Example of a P1 story phase:

```markdown
## Phase 3: User Story 1 - Create a list (Priority: P1)

### Slice: create a list and see it after reload

- [ ] T006 [US1] Write the failing end-to-end test "create a list, reload, see it" in ui/e2e/create-list.spec.ts
- [ ] T007 [P] [US1] Add the ListTitle type in src/domain/list.ts
- [ ] T008 [P] [US1] Store and read a list in src/storage/lists.ts
- [ ] T009 [US1] Add POST /lists and GET /lists/{id} in src/api/lists.ts
- [ ] T010 [US1] Add the form and the list page in ui/src/routes/
- [ ] T011 [US1] **End to end**: run ui/e2e/create-list.spec.ts on the composed system; it passes

### Increment: reject a blank title; show a notice when storage is down

- [ ] T012 [US1] Write the failing end-to-end tests for both scenarios in ui/e2e/create-list.spec.ts
- [ ] T013 [US1] Reject a blank title in src/domain/list.ts and map it to 400 in src/api/lists.ts
- [ ] T014 [US1] Map a storage failure to 503 and show the notice in ui/src/routes/
- [ ] T015 [US1] **End to end**: run ui/e2e/create-list.spec.ts; every scenario passes

**Checkpoint**: User Story 1 works end to end
```
