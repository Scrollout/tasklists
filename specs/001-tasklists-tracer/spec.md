# Feature Specification: Tasklists Tracer

**Feature Branch**: `001-tasklists-tracer`

**Created**: 2026-12-05

**Status**: Draft

**Input**: User description: "Tracer feature for the Tasklists Demo (constitution Principle I).
P1: a user creates a task list, adds a task to it, and still sees the task after reloading the
page. Keep P1 to this one journey, including its failures: empty or too-long list or task title,
list not found, saving fails, loading fails, the same task submitted twice, and two users adding
tasks to the same list at the same time. P2: the user marks a task as done and sees it stay done
after reload, including the case where two users change the same task at the same time.
Out of scope: editing, reordering, deleting, multiple users' accounts, sign-in."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create a list, add a task, see it after reload (Priority: P1)

A user creates a task list with a title and lands on the list's page.
The user adds a task to the list and sees it at the end of the list.
The user reloads the page and still sees the list and the task.
If the input is invalid, the list cannot be found, or saving or loading fails, the user sees what
went wrong and what to do next, without losing what they typed.

This story is the end-to-end tracer: entry → validation → save → display → reload.

**Why this priority**: It is the smallest journey that proves a task is entered, checked, stored,
and shown again. Every later story extends it.

**Independent Test**: Create a list, add a task, reload the page, and confirm the list title and
the task are shown. Then repeat each failure scenario below and confirm its message.

**Acceptance Scenarios**:

1. **Given** the home page, **When** the user enters "Groceries" and creates the list, **Then**
   the list's page opens at its own address, shows the title "Groceries", and shows the
   empty-list message
2. **Given** the user enters "  Groceries  " as a list title, **When** the user creates the list,
   **Then** the list's page shows the title "Groceries" without the leading and trailing spaces
3. **Given** the home page, **When** the user submits a list title that is empty or only spaces,
   **Then** no list is created, the entered text stays in the field, and the page shows that a
   title is required
4. **Given** the home page, **When** the user submits a list title of 101 characters, **Then** no
   list is created, the entered text stays in the field, and the page shows the 100-character
   limit; **When** the user submits a list title of exactly 100 characters, **Then** the list is
   created
5. **Given** the empty list "Groceries", **When** the user adds the task "Buy milk", **Then**
   "Buy milk" appears at the end of the list as open, the empty-list message disappears, and the
   task field is cleared
6. **Given** the list "Groceries" with the task "Buy milk", **When** the user reloads the page,
   **Then** the page shows the title "Groceries" and the task "Buy milk"
7. **Given** the user added "Buy milk" and then "Buy bread", **When** the user reloads the page,
   **Then** "Buy milk" is shown above "Buy bread"
8. **Given** the list's page, **When** the user submits a task title that is empty or only spaces,
   **Then** no task is added, the entered text stays in the field, and the page shows that a
   title is required
9. **Given** the list's page, **When** the user submits a task title of 201 characters, **Then**
   no task is added, the entered text stays in the field, and the page shows the 200-character
   limit; **When** the user submits a task title of exactly 200 characters, **Then** the task is
   added
10. **Given** the list's page, **When** the user submits a task title of exactly 200 characters
    that includes "é" and "👍", **Then** the task is added, because each counts as one character
11. **Given** the list contains the task "Buy milk", **When** the user adds another task
    "Buy milk", **Then** the list shows two tasks titled "Buy milk"; **Given** a list
    "Groceries" exists, **When** the user creates another list "Groceries", **Then** a second,
    separate list opens at a different address
12. **Given** a list address that matches no list, **When** the user opens it, **Then** the page
    shows a list-not-found message and a link to create a new list
13. **Given** the system cannot store data, **When** the user adds the task "Buy milk", **Then**
    the page shows that saving failed, "Buy milk" stays in the task field, and no task is shown
    as saved; **When** storing works again and the user submits again, **Then** "Buy milk" is
    stored once
14. **Given** the system cannot store data, **When** the user creates the list "Groceries",
    **Then** the page shows that saving failed, "Groceries" stays in the title field, and no list
    page opens
15. **Given** the system cannot load data, **When** the user opens or reloads a list's page,
    **Then** the page shows that loading failed and offers a retry, and does not show the list
    as empty
16. **Given** the user submits the task "Buy milk", **When** the same submission reaches the
    system twice (e.g. a double click or a retry after a lost response), **Then** the list shows
    "Buy milk" once after reload
17. **Given** the user creates the list "Groceries", **When** the same submission reaches the
    system twice, **Then** exactly one list "Groceries" is created
18. **Given** two users have the same list open, **When** each adds a task before either page
    shows the other's task, **Then** after reload both users see both tasks, each exactly once
19. **Given** a list "Groceries" created by one user, **When** a second user opens the list's
    address in another browser, **Then** the second user sees the list and can add a task to it

---

### User Story 2 - Mark a task as done (Priority: P2)

A user marks an open task as done and sees it shown as done in the same position.
After reloading the page, the task is still done.
If another user marked the same task done first, the user is told so.
If saving fails, the task stays open and the user can try again.

**Why this priority**: It adds the first change to a stored task and the first conflict between
users, extending the P1 tracer without adding new pages.

**Independent Test**: Using a list with tasks from Story 1, mark a task done, reload, and confirm
it is still done. Then repeat the conflict and failure scenarios below.

**Acceptance Scenarios**:

1. **Given** a list with the open task "Buy milk", **When** the user marks it done, **Then**
   "Buy milk" is shown as done in the same position
2. **Given** "Buy milk" is done, **When** the user reloads the page, **Then** "Buy milk" is still
   shown as done
3. **Given** "Buy milk" is done, **When** the user views the list, **Then** no mark-as-done action
   is offered for "Buy milk"
4. **Given** two users see "Buy milk" as open, **When** both mark it done before either page shows
   the other's change, **Then** the task is stored as done once, one user sees it as done, the
   other user sees it as done with a notice that another user already marked it done, and after
   reload both see it as done
5. **Given** the system cannot store data, **When** the user marks "Buy milk" done, **Then**
   "Buy milk" stays shown as open, the page shows that saving failed, and the user can try again

---

### Edge Cases

- Title is only spaces → treated as empty and rejected (FR-002, FR-003, FR-006)
- Title at the limit (100 for lists, 200 for tasks) → accepted; one character over → rejected
  (FR-004, FR-007)
- Title contains accented letters or emoji → each counts as one character (FR-002)
- Task title matches an existing task in the same list → accepted as a separate task (FR-008);
  list titles may also repeat
- Same submission reaches the system twice → stored once (FR-015)
- Two users add tasks to the same list before either page shows the other's task → both stored,
  each once, in the order stored (FR-010, FR-016)
- A user's page does not show another user's new task → it appears on reload (FR-009)
- List address matches no list → list-not-found message (FR-012)
- Storing fails while creating a list, adding a task, or marking done → saving-failed message,
  input kept, nothing shown as saved (FR-013, FR-019)
- Loading fails → loading-failed message with retry; list not shown as empty (FR-014)
- Two users mark the same task done before either page shows the other's change → done once;
  the later user is told it was already done (FR-018)
- Done task → no action to mark it open again or done again (FR-020)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** (Event-driven): **When** the user submits a new list title, System SHALL store the
  list and open the list's page at its own address
- **FR-002** (Ubiquitous): System SHALL remove leading and trailing spaces from list and task
  titles before checking and storing them, and SHALL count title length in characters as the
  user sees them (e.g. "é" → 1, "👍" → 1)
- **FR-003** (Unwanted behavior): **If** a submitted list title is empty, **then** System SHALL
  create no list, keep the entered text, and show that a title is required
- **FR-004** (Unwanted behavior): **If** a submitted list title is longer than 100 characters,
  **then** System SHALL create no list, keep the entered text, and show the 100-character limit
- **FR-005** (Event-driven): **When** the user submits a new task title on a list's page, System
  SHALL store the task as open in that list, show it at the end of the list, and clear the task
  field
- **FR-006** (Unwanted behavior): **If** a submitted task title is empty, **then** System SHALL
  add no task, keep the entered text, and show that a title is required
- **FR-007** (Unwanted behavior): **If** a submitted task title is longer than 200 characters,
  **then** System SHALL add no task, keep the entered text, and show the 200-character limit
- **FR-008** (Ubiquitous): System SHALL accept a list title or task title that matches an
  existing title and store it as a separate list or task
- **FR-009** (Event-driven): **When** the user opens or reloads a list's page, System SHALL show
  the list title and every task stored in that list at that moment, each as open or done
- **FR-010** (Ubiquitous): System SHALL show the tasks of a list in the order System stored them,
  oldest first
- **FR-011** (State-driven): **While** a list has no tasks, System SHALL show an empty-list
  message on the list's page
- **FR-012** (Unwanted behavior): **If** the user opens a list address that matches no list,
  **then** System SHALL show a list-not-found message and a link to create a new list
- **FR-013** (Unwanted behavior): **If** System cannot store a new list or task, **then** System
  SHALL show that saving failed, keep the entered text, show nothing as saved, and let the user
  submit again
- **FR-014** (Unwanted behavior): **If** System cannot load a list's page, **then** System SHALL
  show that loading failed and offer a retry, and SHALL NOT show the list as empty
- **FR-015** (Unwanted behavior): **If** the same create-list or add-task submission reaches
  System more than once (e.g. a double click or a retry after a lost response), **then** System
  SHALL store the list or task once
- **FR-016** (Unwanted behavior): **If** two or more users add tasks to the same list before
  either page shows the other's task, **then** System SHALL store every task exactly once
- **FR-017** (Event-driven): **When** the user marks an open task as done, System SHALL store the
  task as done and show it as done in the same position
- **FR-018** (Unwanted behavior): **If** the user marks a task done after another user already
  marked it done, **then** System SHALL keep the task done once, show it as done, and tell the
  user that another user already marked it done
- **FR-019** (Unwanted behavior): **If** System cannot store a task as done, **then** System SHALL
  keep showing the task as open, show that saving failed, and let the user try again
- **FR-020** (State-driven): **While** a task is done, System SHALL NOT offer an action to change
  that task
- **FR-021** (Ubiquitous): System SHALL let anyone who opens a list's address view the list, add
  tasks to it, and mark its tasks done, without signing in

### Key Entities

- **Task List**: a named collection of tasks. Has a title (1–100 characters), its own address,
  and its tasks in the order stored
- **Task**: one item in exactly one task list. Has a title (1–200 characters), a status
  (open or done), and its position by the order stored. A new task is open; a done task stays
  done

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of tasks confirmed as saved are shown after reload, across all acceptance
  scenarios
- **SC-002**: 95% of task additions appear in the list within 1 second of submitting, while 50
  users each add one task per second
- **SC-003**: When 50 users each add one task to the same list within the same second, the list
  shows exactly 50 new tasks, none missing or duplicated, in 100 of 100 repeated trials
- **SC-004**: When 2 users mark the same open task done before either page shows the other's
  change, the task is stored as done once and exactly one user sees the "already marked done"
  notice, in 100 of 100 repeated trials
- **SC-005**: Every failure listed in Edge Cases shows a message stating what went wrong and what
  to do next, and keeps the user's entered text, in 100% of its acceptance scenarios
- **SC-006**: In a walkthrough with 5 first-time users, at least 4 create a list, add a task, and
  find the task after reload without help

## Assumptions

- No accounts or sign-in; access by list address is defined in FR-021
- Users reach a list through its address (e.g. a bookmark or a shared link); browsing or searching
  all lists is out of scope
- Live updates are out of scope; users see other users' changes on reload (FR-009)
- Marking a done task as open again is out of scope, as part of editing (FR-020)
- Out of scope: editing titles, reordering, deleting lists or tasks, user accounts, sign-in
- Title limits (100 for lists, 200 for tasks) are defaults chosen for this demo
- The interface is in English only
- Users use a current desktop or mobile web browser
