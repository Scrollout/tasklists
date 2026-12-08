---
type: Constitution Principle
title: "VIII. Container-Native Operations"
description: Every component runs as a minimal, locked-down container.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: constitution-viii-container-native-operations
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
---

# VIII. Container-Native Operations

Every runtime component runs as a locked-down OCI container, and local runs and CI share one `compose.yaml`. The API reports health, shuts down gracefully, reads configuration from the environment, and logs JSON. Images pass a vulnerability scan.[^constitution-viii-container-native-operations] The full text is in [Constitution, Principle VIII](../../../.specify/memory/constitution.md#viii-container-native-operations).

# Related

- [07 Deployment View](../sections/07-deployment-view.md)
- [Stack: Containers](../decisions/stack-containers.md)

[^constitution-viii-container-native-operations]: Constitution, Principle VIII
