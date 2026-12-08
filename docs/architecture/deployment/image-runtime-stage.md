---
type: Deployment Node
title: Image runtime stage
description: The last `Dockerfile` stage is a distroless non-root image that holds only the `tasklists` binary and the built UI.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: dockerfile
    resource: ../../../Dockerfile
    title: Dockerfile
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
---

# Image runtime stage

The runtime stage starts from a distroless static base image. It copies the `tasklists` binary and the built UI from the [build stages](image-build-stages.md).[^dockerfile] It is part of the [deployment view](../sections/07-deployment-view.md) and is the [container image](../building-blocks/image.md) that the [api service](api-service.md) runs.

# Runtime properties

- The image runs as the `nonroot` user.[^dockerfile]
- It exposes the HTTP port of the API and starts `/app/tasklists` as its entry point.[^dockerfile] The port is defined in the [Dockerfile](../../../Dockerfile).
- The base image is the one that [Principle VIII](../principles/viii-container-native-operations.md) names for the API: `gcr.io/distroless/static`.[^constitution-viii]
- The binary is the [API](../building-blocks/api.md). The UI files are the [UI](../building-blocks/ui.md), served by the API.[^dockerfile]

[^dockerfile]: Dockerfile

[^constitution-viii]: Constitution, Principle VIII
