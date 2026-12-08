---
type: Building Block
title: UI
description: Svelte application with pages and components that calls only the public API.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: package
    resource: ../../../ui/package.json
    title: UI package manifest
  - id: client
    resource: ../../../ui/src/lib/api/client.ts
    title: UI API client
  - id: routes
    resource: ../../../ui/src/routes
    title: UI routes
  - id: components
    resource: ../../../ui/src/lib/components
    title: UI components
  - id: research-r9
    resource: ../../../specs/001-tasklists-tracer/research.md#r9-ui-architecture-us1us3
    title: Research R9, UI architecture
---

# UI

The UI is a Svelte application in `ui/`.[^package] It has a home route and a list route under `routes/`.[^routes] Components such as forms, task items, and notices live in `lib/components/`.[^components] The block belongs to the [building block view](../sections/05-building-block-view.md) and follows [Principle IV](../principles/iv-layered-architecture.md).

The decision for its structure and hosting is [001 R9](../decisions/001-r9.md).[^research-r9]

# Dependencies

- Calls the [api](api.md) over HTTP with a generated client.[^client]
- No Cargo crate is a dependency of the UI.[^package]

[^package]: UI package manifest

[^client]: UI API client

[^routes]: UI routes

[^components]: UI components

[^research-r9]: Research R9, UI architecture
