---
type: Constitution Principle
title: "X. Build-Time Compilation"
description: All compilation and code generation happen during the image build, and generated code is not committed.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:03:59Z" }
sources:
  - id: constitution-x-build-time-compilation
    resource: ../../../.specify/memory/constitution.md#x-build-time-compilation
    title: Constitution, Principle X
---

# X. Build-Time Compilation

Compilation, code generation, and asset processing happen during the image build, never at start or at request time. Runtime images hold release artifacts only, and one image per commit moves through the environments. Generated code is not committed; the SQLx query metadata is the only exception.[^constitution-x-build-time-compilation] The full text is in [Constitution, Principle X](../../../.specify/memory/constitution.md#x-build-time-compilation).

# Related

- [07 Deployment View](../sections/07-deployment-view.md)
- [Stack: Image build cache](../decisions/stack-image-build-cache.md)

[^constitution-x-build-time-compilation]: Constitution, Principle X
