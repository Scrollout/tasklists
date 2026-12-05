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

## Clarifications

### Session 2026-12-05

- Q: After a task is marked done, should a user be able to mark it open again? → A: Yes. Done and
  open can be switched either way. If a user changes a task that another user changed since the
  user's page loaded it, System rejects the change, shows the current status, and shows a
  "changed by another user" notice
- Q: Should a list's address be impossible to guess, so only people who were given the link can
  find the list? → A: Yes. Addresses are long and random; only people with the link can open a
  list; System offers no way to list or find other lists
- Q: How many tasks can one list hold, and how many does the list page show at once? → A: Up to
  100 tasks per list, all shown at once; adding a 101st task is rejected with a "list is full"
  message
- Q: Should the system limit how often one visitor can create lists, add tasks, or change tasks?
  → A: Yes. Each visitor, identified by network address, can make up to 30 changes in any
  60-second window; beyond that, the change is rejected with a "too many requests, try again in
  N seconds" message, and the entered text is kept
- Q: Should the home page remember the lists a person created or opened in this browser, so they
  can return without saving the link? → A: Yes, as a P3 story: the home page shows "Your lists",
  the lists created or opened in this browser, newest first, kept only in this browser
- Q: When a list or task title contains the invisible NUL character, which cannot be stored,
  what should happen? → A: Reject it. Nothing is stored, the entered text stays in the field,
  and the page asks the user to remove the invalid character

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
20. **Given** the list "Groceries" exists, **When** a user opens an address made by changing one
    character of its address, or the address of a list created just before or after it, with
    one character changed, **Then** the page shows the list-not-found message, and no page
    offers a way to list or search all lists
21. **Given** a list with 99 tasks, **When** the user adds "Buy milk", **Then** the task is added
    and the page shows all 100 tasks at once; **When** the user then adds "Buy bread", **Then**
    no task is added, "Buy bread" stays in the task field, and the page shows that the list is
    full at 100 tasks
22. **Given** a list with 99 tasks open for two users, **When** each adds a task before either
    page shows the other's task, **Then** exactly one task is added, and the other user sees the
    "list is full" message with the entered text kept
23. **Given** a visitor made 30 changes in the last 60 seconds, **When** the visitor adds the task
    "Buy milk", **Then** no task is added, "Buy milk" stays in the task field, and the page shows
    "too many requests" with the number of seconds to wait; **When** the visitor waits that long
    and submits again, **Then** "Buy milk" is added
24. **Given** the home page or a list's page, **When** the user submits a list or task title that
    contains the invisible NUL character, **Then** no list or task is stored, the entered text
    stays in the field, and the page asks the user to remove the invalid character

---

### User Story 2 - Mark a task as done or open (Priority: P2)

A user marks an open task as done and sees it shown as done in the same position.
The user can mark a done task as open again.
After reloading the page, the task shows the last stored status.
If another user changed the same task since the user's page loaded it, the user's change is
rejected and the user sees the current status with a notice.
If saving fails, the task keeps its previous status and the user can try again.

**Why this priority**: It adds the first change to a stored task and the first conflict between
users, extending the P1 tracer without adding new pages.

**Independent Test**: Using a list with tasks from Story 1, mark a task done, reload, and confirm
it is still done; mark it open, reload, and confirm it is open. Then repeat the conflict and
failure scenarios below.

**Acceptance Scenarios**:

1. **Given** a list with the open task "Buy milk", **When** the user marks it done, **Then**
   "Buy milk" is shown as done in the same position
2. **Given** "Buy milk" is done, **When** the user reloads the page, **Then** "Buy milk" is still
   shown as done
3. **Given** "Buy milk" is done, **When** the user marks it open, **Then** "Buy milk" is shown as
   open in the same position, and stays open after reload
4. **Given** two users see "Buy milk" as open, **When** both mark it done before either page shows
   the other's change, **Then** the first change is stored, the second user's change is
   rejected, the second user sees "Buy milk" as done with a "changed by another user" notice,
   and after reload both see it as done
5. **Given** two users see "Buy milk" as open, and the first user marks it done and then open
   again, **When** the second user, whose page was not reloaded, marks it done, **Then** the
   second user's change is rejected, the second user sees "Buy milk" as open with a
   "changed by another user" notice, and the task stays open
6. **Given** the system cannot store data, **When** the user marks "Buy milk" done, **Then**
   "Buy milk" stays shown as open, the page shows that saving failed, and the user can try again

---

### User Story 3 - Return to your lists from the home page (Priority: P3)

A user creates or opens lists in a browser.
Later, the user opens the home page in the same browser and sees "Your lists", with the most
recently created or opened list first.
The user selects a list and lands on its page without needing the saved link.
Other browsers and other people never see this browser's lists.

**Why this priority**: Addresses cannot be guessed and there is no overview of lists, so a user who
closes the tab without saving the link loses the list. This story removes that risk without
breaking privacy. It extends the P1 tracer and is not needed to prove it.

**Independent Test**: In one browser, create a list, open another list from its link, close the
tab, open the home page, and confirm both lists are shown newest first and open their pages.
Then open the home page in a second browser and confirm neither list is shown.

**Acceptance Scenarios**:

1. **Given** the user created "Groceries" in this browser, **When** the user opens the home page,
   **Then** "Your lists" shows "Groceries", and selecting it opens the list's page
2. **Given** the user created "Groceries" and then opened "Work" from a shared link, **When** the
   user opens the home page, **Then** "Your lists" shows "Work" above "Groceries"
3. **Given** a browser that has not created or opened any list, **When** the user opens the home
   page, **Then** no "Your lists" section is shown
4. **Given** "Groceries" is remembered in one browser, **When** a user opens the home page in a
   different browser, **Then** "Groceries" is not shown there
5. **Given** 50 lists are remembered in this browser, **When** the user opens a 51st list,
   **Then** "Your lists" shows the 50 most recently created or opened lists, and the least
   recently used one is no longer shown
6. **Given** the browser does not allow sites to store data, **When** the user creates a list
   and then opens the home page, **Then** no "Your lists" section is shown, and creating lists,
   adding tasks, and changing status still work

---

### Edge Cases

- Title is only spaces → treated as empty and rejected (FR-002, FR-003, FR-006)
- Title at the limit (100 for lists, 200 for tasks) → accepted; one character over → rejected
  (FR-004, FR-007)
- Title contains accented letters or emoji → each counts as one character (FR-002)
- Title contains the invisible NUL character, which cannot be stored → rejected with an
  invalid-character message; text kept (FR-030)
- Task title matches an existing task in the same list → accepted as a separate task (FR-008);
  list titles may also repeat
- Same submission reaches the system twice → stored once (FR-015)
- Two users add tasks to the same list before either page shows the other's task → both stored,
  each once, in the order stored (FR-010, FR-016)
- A user's page does not show another user's new task → it appears on reload (FR-009)
- List address matches no list → list-not-found message (FR-012)
- List already has 100 tasks → new task rejected with a "list is full" message (FR-023)
- Two users add a task to a list with 99 tasks at the same moment → exactly one is added; the
  other user sees the "list is full" message (FR-016, FR-023)
- A visitor makes more than 30 changes in 60 seconds → change rejected with a
  "too many requests" message and wait time; input or previous status kept (FR-024)
- Several people share one network address (e.g. an office) → they share one limit of 30
  changes in 60 seconds (FR-024)
- A browser has remembered 50 lists and the user opens another → the least recently created or
  opened list is forgotten (FR-025)
- The user clears browser data or switches browser → "Your lists" starts empty; lists stay
  reachable by address (FR-025, FR-028)
- The browser does not allow sites to store data → no "Your lists"; all other features work
  (FR-029)
- Someone guesses or alters a list address → list-not-found message; addresses of lists created
  one after another share no guessable pattern (FR-012, FR-022)
- Storing fails while creating a list, adding a task, or changing a task's status →
  saving-failed message, input or previous status kept, nothing shown as saved (FR-013, FR-019)
- Loading fails → loading-failed message with retry; list not shown as empty (FR-014)
- A user changes a task that another user changed since the user's page loaded it, even if the
  status is now the same as before → change rejected; current status and a
  "changed by another user" notice shown (FR-018)
- A task switches between open and done any number of times (FR-017, FR-020)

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
  either page shows the other's task, **then** System SHALL store every task exactly once, up to
  the 100-task limit in FR-023
- **FR-017** (Event-driven): **When** the user marks an open task as done, System SHALL store the
  task as done and show it as done in the same position
- **FR-018** (Unwanted behavior): **If** the user changes a task's status after another user
  changed that task since the user's page loaded it, **then** System SHALL reject the change,
  show the task's current status, and show a "changed by another user" notice
- **FR-019** (Unwanted behavior): **If** System cannot store a task's new status, **then** System
  SHALL keep showing the task's previous status, show that saving failed, and let the user try
  again
- **FR-020** (Event-driven): **When** the user marks a done task as open, System SHALL store the
  task as open and show it as open in the same position
- **FR-021** (Ubiquitous): System SHALL let anyone who opens a list's address view the list, add
  tasks to it, and mark its tasks done or open, without signing in
- **FR-022** (Ubiquitous): System SHALL give each list a random address that cannot be worked out
  from any other list's address or from the order lists were created, and SHALL offer no way to
  list or search all lists
- **FR-023** (Unwanted behavior): **If** the user submits a new task to a list that already has
  100 tasks, **then** System SHALL add no task, keep the entered text, and show that the list is
  full at 100 tasks
- **FR-024** (Unwanted behavior): **If** a visitor, identified by network address, submits more
  than 30 changes (creating a list, adding a task, or changing a task's status) in any 60-second
  window, **then** System SHALL reject each change over the limit, keep the entered text or the
  task's previous status, and show "too many requests" with the number of seconds to wait
- **FR-025** (Event-driven): **When** the user creates or opens a list, System SHALL remember the
  list's address and title in that browser, keeping at most the 50 most recently created or
  opened lists
- **FR-026** (Event-driven): **When** the user opens the home page, System SHALL show "Your lists"
  with the lists remembered in that browser, most recently created or opened first, each opening
  its list's page when selected
- **FR-027** (State-driven): **While** no lists are remembered in the browser, System SHALL NOT
  show the "Your lists" section on the home page
- **FR-028** (Ubiquitous): System SHALL keep each browser's remembered lists only in that browser,
  never shown to other browsers or people
- **FR-029** (Unwanted behavior): **If** the browser does not allow sites to store data, **then**
  System SHALL NOT show the "Your lists" section, and SHALL keep creating lists, adding tasks,
  and changing task status working
- **FR-030** (Unwanted behavior): **If** a submitted list or task title contains the invisible NUL
  character, which System cannot store, **then** System SHALL store no list or task, keep the
  entered text, and show that the title contains an invalid character

### Key Entities

- **Task List**: a named collection of tasks. Has a title (1–100 characters), its own random,
  unguessable address, and up to 100 tasks in the order stored
- **Task**: one item in exactly one task list. Has a title (1–200 characters), a status
  (open or done), and its position by the order stored. A new task is open; its status can
  switch between open and done any number of times
- **Remembered List**: one entry in a browser's "Your lists". Has the list's address, its title,
  and when the list was last created or opened in that browser. A browser keeps up to 50 entries

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of tasks confirmed as saved are shown after reload, across all acceptance
  scenarios
- **SC-002**: 95% of task additions appear in the list within 1 second of submitting, while 50
  users, each on a different network address, add one task every 2 seconds
- **SC-003**: When 50 users, each on a different network address, add one task each to the same
  empty list within the same second, the list shows exactly 50 new tasks, none missing or
  duplicated, in 100 of 100 repeated trials
- **SC-004**: When 2 users change the same task's status before either page shows the other's
  change, exactly one change is stored and the other user sees the "changed by another user"
  notice, in 100 of 100 repeated trials
- **SC-005**: Every rejected or failed change shows a message stating what went wrong and what to
  do next, and keeps the user's entered text or the task's previous status, in 100% of its
  acceptance scenarios
- **SC-006**: In a walkthrough with 5 first-time users, at least 4 create a list, add a task, and
  find the task after reload without help
- **SC-007**: Of 1,000,000 randomly generated list addresses tried against 10,000 stored lists,
  0 open a list
- **SC-008**: When one visitor submits 100 changes within 60 seconds, exactly 30 are stored and 70
  are rejected with the "too many requests" message
- **SC-009**: In a walkthrough with 5 first-time users who close the tab after creating a list,
  at least 4 return to the list from the home page without help

## Assumptions

- No accounts or sign-in; access by list address is defined in FR-021
- Users reach a list through its address (e.g. a bookmark or a shared link) or through
  "Your lists" in the same browser; there is no overview of all lists (FR-022, FR-026)
- Live updates are out of scope; users see other users' changes on reload (FR-009)
- Out of scope: editing titles, reordering, deleting lists or tasks, user accounts, sign-in
- Limits are defaults chosen for this demo: titles 100/200 characters, 100 tasks per list,
  30 changes per visitor in 60 seconds, 50 remembered lists per browser
- The interface is in English only
- Users use a current desktop or mobile web browser
