---
type: Risk
title: Image size not compared with main
description: The perf gate does not compare the API image size with the main baseline, so a size regression within budget passes CI.
tags: ["11"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T11:33:08Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: justfile
    resource: ../../../justfile
    title: justfile, recipes image-check and perf-measure
---

# Image size not compared with main

Principle VII requires that a regression against the `main` baseline fails CI, even within
budget.[^constitution-vii] The recipe `perf-measure` writes the summary that the `perf` gate
compares, and that summary does not hold the image size.[^justfile] The recipe `image-check`
compares the size with its budget only.[^justfile] The PostgreSQL memory limit is not in the
summary either.[^justfile] This risk is part of the
[risks and technical debts](../sections/11-risks-and-technical-debts.md).

# Effect

An image that grows by more than the allowed change passes CI while it stays within its budget.
See [image size](../quality/image-size.md) and
[no performance regression](../quality/performance-regression.md).[^justfile]

# Concerns

- Building block: [image](../building-blocks/image.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).

[^constitution-vii]: Constitution, Principle VII

[^justfile]: justfile, recipes image-check and perf-measure
