# Implementation Plan: Bookmarks

**Spec**: [spec.md](spec.md) (test fixture for the tracer-tasks preset; not a real feature)

## Technical Context

- **Language**: TypeScript 5 (Node 24) for the API; SvelteKit 2 for the UI
- **Storage**: PostgreSQL 18 through `pg`; migrations in `api/migrations/`
- **Testing**: Vitest (unit, component), Playwright (end to end against the composed containers)
- **Run**: `docker compose up` builds the API and UI images and starts PostgreSQL
- **Commands**: `npm run lint`, `npm test`, `npm run e2e`

## Project Structure

```text
api/src/domain/        Bookmark, Url, Title, Tag, Version
api/src/storage/       BookmarkRepository (PostgreSQL)
api/src/routes/        POST /bookmarks, GET /bookmarks, PUT /bookmarks/{id}/tags
api/migrations/        0001_bookmarks.sql, 0002_tags.sql
ui/src/routes/         + page (form and list), filter by tag
ui/e2e/                Playwright tests per acceptance scenario
compose.yaml           api, ui, postgres
```

## Decisions

- Tag changes carry the bookmark `version`; a stale version returns `409`
- Storage errors map to `503` with problem type `storage-unavailable`
- No authentication: bookmarks are per browser, keyed by an anonymous visitor ID cookie
