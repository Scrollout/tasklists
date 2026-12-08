---
type: Building Block
title: Container image
description: Multi-stage build of the `tasklists` binary and the built UI into one runtime image.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: dockerfile
    resource: ../../../Dockerfile
    title: Dockerfile
  - id: research-r13
    resource: ../../../specs/001-tasklists-tracer/research.md#r13-containers-and-build-principles-viii-x
    title: Research R13, containers and build
---

# Container image

The `Dockerfile` builds the UI and the `tasklists` binary in separate stages.[^dockerfile] The runtime stage copies both and nothing else.[^dockerfile] The block belongs to the [building block view](../sections/05-building-block-view.md). [Principle VIII](../principles/viii-container-native-operations.md) and [Principle X](../principles/x-build-time-compilation.md) motivate it.[^research-r13]

The decision for the stages is [001 R13](../decisions/001-r13.md).[^research-r13]

# Dependencies

- Depends on [api](api.md): it builds the `api` package.[^dockerfile]
- Depends on the [UI](ui.md): it copies the UI build.[^dockerfile]

[^dockerfile]: Dockerfile

[^research-r13]: Research R13, containers and build
