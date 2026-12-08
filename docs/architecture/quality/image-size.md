---
type: Quality Scenario
title: Image size
description: The API container image stays within the size budget that Principle VII sets.
tags: ["10", performance]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:33:08Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: justfile
    resource: ../../../justfile
    title: justfile
---

# Image size

Stimulus: CI builds the API image on a pull request. Measure: the uncompressed size of the image,
against the budget in the [Principle VII table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii]
This scenario is part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

The recipe `just image-check` reads the image size and fails if it is over the `image_budget_bytes`
variable of the [justfile](../../../justfile).[^justfile] The `just perf` summary does not hold
the size, so the `perf` gate does not compare it with the `main` baseline
([no performance regression](performance-regression.md),
[risk](../risks/image-size-not-compared.md)).[^justfile]

# Measured on

- Building block: [image](../building-blocks/image.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R13, containers and build](../decisions/001-r13.md),
  [stack: containers](../decisions/stack-containers.md),
  [stack: image checks](../decisions/stack-image-checks.md).

[^constitution-vii]: Constitution, Principle VII

[^justfile]: justfile
