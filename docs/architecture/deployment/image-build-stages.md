---
type: Deployment Node
title: Image build stages
description: The `Dockerfile` builds the UI and the static Rust binary in separate stages on the build host.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: dockerfile
    resource: ../../../Dockerfile
    title: Dockerfile
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: constitution-x
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
---

# Image build stages

The `Dockerfile` is a multi-stage build. Every compile, code-generation, and asset step runs in a build stage, and the runtime image holds only release artifacts.[^dockerfile] The stages belong to the [deployment view](../sections/07-deployment-view.md) and produce the [container image](../building-blocks/image.md). The [runtime stage](image-runtime-stage.md) receives their output.

# Stages

| Stage                       | Task                                                                                                                                                                                 |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `ui-build`                  | Installs the npm packages, generates the client and limits from the OpenAPI file, and builds the prerendered UI bundle.[^dockerfile] It produces the [UI](../building-blocks/ui.md). |
| `rust-chef`, `rust-planner` | Prepare the toolchain and a `cargo-chef` recipe, so the dependency build is cached across source changes.[^dockerfile]                                                               |
| `rust-build`                | Builds the `tasklists` binary of the [API](../building-blocks/api.md) as a static `musl` release for the target platform.[^dockerfile]                                               |

- Build stages run on the build host and cross-compile for the target architecture. They need no emulation.[^dockerfile]
- The base images and tool versions are pinned in the [Dockerfile](../../../Dockerfile), the only place that defines them.
- [Principle VIII](../principles/viii-container-native-operations.md) asks for multi-stage builds and digest pins.[^constitution-viii] [Principle X](../principles/x-build-time-compilation.md) asks for compilation at build time.[^constitution-x]

CI builds the image once in the [CI image job](ci-image-job.md).

[^dockerfile]: Dockerfile

[^constitution-viii]: Constitution, Principle VIII

[^constitution-x]: Constitution, Principle X
