# Feature Specification: Bookmarks

**Feature Branch**: `003-bookmarks` (test fixture for the tracer-tasks preset; not a real feature)

## User Scenarios & Testing

### User Story 1 - Save a link and see it after reload (Priority: P1)

A visitor saves a web link with a title and sees it in their bookmark list, also after a reload.

**Acceptance Scenarios**:

1. **Given** an empty list, **When** the visitor saves `https://example.org` titled "Example", **Then** the list shows "Example", also after a reload.
2. **Given** the form, **When** the visitor saves a blank title, **Then** the form shows "Enter a title" and nothing is saved.
3. **Given** the form, **When** the visitor saves a link that is not an `http` or `https` URL, **Then** the form shows "Enter a web address" and nothing is saved.
4. **Given** storage is down, **When** the visitor saves a link, **Then** the page shows "Bookmarks are unavailable; try again" and keeps the input.

### User Story 2 - Tag a bookmark (Priority: P2)

A visitor adds a tag to a saved bookmark and filters the list by that tag.

**Acceptance Scenarios**:

1. **Given** a saved bookmark, **When** the visitor adds the tag "docs", **Then** the bookmark shows "docs", also after a reload.
2. **Given** bookmarks tagged "docs" and "news", **When** the visitor filters by "docs", **Then** only "docs" bookmarks show.
3. **Given** another visitor changed the bookmark first, **When** the visitor adds a tag, **Then** the page shows "This bookmark changed; reload it" and the tag is not saved.

## Requirements

- **FR-001**: The system SHALL save a bookmark with a URL (http or https, at most 2,000 characters) and a title (1–200 characters).
- **FR-002**: If the title is blank, then the system SHALL reject the bookmark and show "Enter a title".
- **FR-003**: If the URL is not http or https, then the system SHALL reject the bookmark and show "Enter a web address".
- **FR-004**: If storage cannot be read or written, then the system SHALL show "Bookmarks are unavailable; try again" and keep the input.
- **FR-005**: The system SHALL store up to 10 tags per bookmark, each 1–30 characters.
- **FR-006**: When the visitor filters by a tag, the system SHALL show only bookmarks with that tag.
- **FR-007**: If a tag change is based on an outdated bookmark version, then the system SHALL reject it and show "This bookmark changed; reload it".
