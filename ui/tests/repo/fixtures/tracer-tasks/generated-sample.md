---

description: "Task list for Bookmarks"
---

# Tasks: Bookmarks

**Input**: Design documents from `ui/tests/repo/fixtures/tracer-tasks/sample-feature/`

**Prerequisites**: plan.md (required), spec.md (required for user stories)

**Tests**: Requested: every acceptance scenario has an end-to-end test (Playwright) in `ui/e2e/`.

**Organization**: Tasks are grouped by user story. Each story is built scenario by scenario, end to end.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2)
- Include exact file paths in descriptions

## Path Conventions

- **Web app**: `api/src/`, `ui/src/`, `ui/e2e/` (see plan.md)

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Create the directories from plan.md: `api/src/{domain,storage,routes}/`, `api/migrations/`, `ui/src/routes/`, `ui/e2e/`
- [ ] T002 Initialize the TypeScript 5 (Node 24) API project with `pg` and Vitest in `api/package.json`
- [ ] T003 Initialize the SvelteKit 2 UI project with Vitest and Playwright in `ui/package.json`
- [ ] T004 [P] Configure `npm run lint` and `npm test` in `api/package.json` and `ui/package.json`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Only what the first slice needs to run end to end

- [ ] T005 Define the api, ui, and postgres services in `compose.yaml` (`docker compose up` builds both images)
- [ ] T006 Add the migration runner and `api/migrations/0001_bookmarks.sql` (bookmarks table: id, visitor ID, url, title)
- [ ] T007 [P] Configure Playwright against the composed containers and add `npm run e2e` in `ui/playwright.config.ts`
- [ ] T008 [P] Add the anonymous visitor ID cookie middleware in `api/src/routes/visitor.ts`

**Checkpoint**: Foundation ready - the first slice can run on the composed system

---

## Phase 3: User Story 1 - Save a link and see it after reload (Priority: P1) 🎯 MVP

**Goal**: A visitor saves a link with a title and sees it in the list, also after reload.

**Independent Test**: Run `ui/e2e/save-bookmark.spec.ts` on the composed system; all four scenarios pass.

### Slice: save a link and see it after reload

- [ ] T009 [US1] Write the failing end-to-end test "save https://example.org titled Example, reload, see Example" in ui/e2e/save-bookmark.spec.ts
- [ ] T010 [P] [US1] Add the Bookmark, Url, and Title types in api/src/domain/bookmark.ts
- [ ] T011 [P] [US1] Add BookmarkRepository save and list in api/src/storage/bookmark-repository.ts
- [ ] T012 [US1] Add POST /bookmarks and GET /bookmarks in api/src/routes/bookmarks.ts
- [ ] T013 [US1] Add the save form and the bookmark list in ui/src/routes/+page.svelte
- [ ] T014 [US1] **End to end**: run ui/e2e/save-bookmark.spec.ts on the composed system; it passes

### Increment: reject a blank title; reject a non-http(s) URL; show a notice when storage is down

- [ ] T015 [US1] Write the failing end-to-end tests for the three scenarios in ui/e2e/save-bookmark.spec.ts
- [ ] T016 [P] [US1] Write the failing unit tests for Title (1-200 characters) and Url (http or https, at most 2,000 characters) in api/src/domain/bookmark.test.ts
- [ ] T017 [US1] Reject a blank title and a non-http(s) URL in api/src/domain/bookmark.ts and map both to 400 in api/src/routes/bookmarks.ts
- [ ] T018 [US1] Map a storage failure to 503 with problem type `storage-unavailable` in api/src/routes/bookmarks.ts
- [ ] T019 [US1] Show "Enter a title", "Enter a web address", and "Bookmarks are unavailable; try again", and keep the input, in ui/src/routes/+page.svelte
- [ ] T020 [US1] **End to end**: run ui/e2e/save-bookmark.spec.ts; every scenario passes

**Checkpoint**: User Story 1 works end to end

---

## Phase 4: User Story 2 - Tag a bookmark (Priority: P2)

**Goal**: A visitor adds a tag to a saved bookmark and filters the list by tag.

**Independent Test**: Run `ui/e2e/tag-bookmark.spec.ts` on the composed system; all three scenarios pass.

### Increment: add a tag and see it after reload; filter by tag

- [ ] T021 [US2] Write the failing end-to-end tests "add docs, reload, see docs" and "filter by docs shows only docs bookmarks" in ui/e2e/tag-bookmark.spec.ts
- [ ] T022 [US2] Add api/migrations/0002_tags.sql (tags per bookmark, version column on bookmarks)
- [ ] T023 [P] [US2] Add the Tag type (1-30 characters, at most 10 per bookmark) and Version in api/src/domain/tag.ts
- [ ] T024 [P] [US2] Add tag storage and the tag filter to BookmarkRepository in api/src/storage/bookmark-repository.ts
- [ ] T025 [US2] Add PUT /bookmarks/{id}/tags and the `tag` filter on GET /bookmarks in api/src/routes/bookmarks.ts
- [ ] T026 [US2] Add the tag input, tag display, and filter control in ui/src/routes/+page.svelte
- [ ] T027 [US2] **End to end**: run ui/e2e/tag-bookmark.spec.ts; the tag and filter scenarios pass

### Increment: reject a tag change on an outdated version

- [ ] T028 [US2] Write the failing end-to-end test "another visitor changed the bookmark first, adding a tag shows This bookmark changed; reload it" in ui/e2e/tag-bookmark.spec.ts
- [ ] T029 [US2] Compare the request `version` on tag change in api/src/storage/bookmark-repository.ts and return 409 from api/src/routes/bookmarks.ts
- [ ] T030 [US2] Send the bookmark `version` with the tag change and show "This bookmark changed; reload it" in ui/src/routes/+page.svelte
- [ ] T031 [US2] **End to end**: run ui/e2e/tag-bookmark.spec.ts and ui/e2e/save-bookmark.spec.ts; every scenario passes

**Checkpoint**: User Stories 1 and 2 both work end to end

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T032 [P] Document `docker compose up`, `npm run lint`, `npm test`, and `npm run e2e` in README.md
- [ ] T033 Run `npm run lint`, `npm test`, and `npm run e2e` across api/ and ui/; all pass

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies
- **Foundational (Phase 2)**: Depends on Setup; holds only what the first slice needs
- **User Stories (Phase 3+)**: Depend on Foundational
  - Sequential in priority order (P1 → P2); US2 extends the list page and routes from US1
- **Polish (Phase 5)**: Depends on all user stories

### Within Each Slice or Increment

- Failing tests first (end-to-end test included)
- Domain and storage before routes; routes before UI
- The **End to end** task closes each group

### Parallel Opportunities

- T004 with T002/T003 after T001; T007 and T008 in Phase 2
- T010 and T011; T016 alongside T015; T023 and T024

---

## Parallel Example: User Story 1

```bash
Task: "Add the Bookmark, Url, and Title types in api/src/domain/bookmark.ts"
Task: "Add BookmarkRepository save and list in api/src/storage/bookmark-repository.ts"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2
2. Complete the US1 slice (T009-T014): first end-to-end run
3. Complete the US1 increment (T015-T020)
4. **STOP and VALIDATE**: run ui/e2e/save-bookmark.spec.ts

### Incremental Delivery

1. Setup + Foundational → first slice end to end
2. US1 faults → MVP
3. US2 increments → each ends with an end-to-end run

## Notes

- [P] tasks = different files, no dependencies
- Commit after each task or logical group
