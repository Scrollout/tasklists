---
type: Quality Scenario
title: API start to ready
description: The API becomes ready within the start budget of Principle VII after its process starts.
tags: ["10", performance]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-vii
    resource: ../../../.specify/memory/constitution.md#vii-resource-efficiency
    title: Constitution, Principle VII
  - id: measure-start-ready
    resource: ../../../scripts/measure-start-ready.sh
    title: scripts/measure-start-ready.sh
  - id: justfile
    resource: ../../../justfile
    title: justfile
---

# API start to ready

Stimulus: the API container starts. Measure: the time from the process start to the first `200`
answer of the readiness URL, against the budget in the [Principle VII
table](../../../.specify/memory/constitution.md#vii-resource-efficiency).[^constitution-vii] This scenario is part of the [quality
requirements](../sections/10-quality-requirements.md).

# Check

[`scripts/measure-start-ready.sh`](../../../scripts/measure-start-ready.sh) takes the time from
Docker's start time of the container.[^measure-start-ready] `just perf-measure` calls it and passes
the result to k6.[^justfile]

# Measured on

- Building block: [api](../building-blocks/api.md), packaged in the [image](../building-blocks/image.md).
- Principle: [Principle VII, resource efficiency](../principles/vii-resource-efficiency.md).
- Decisions: [001 R13, containers and build](../decisions/001-r13.md),
  [stack: containers](../decisions/stack-containers.md).

[^constitution-vii]: Constitution, Principle VII

[^measure-start-ready]: scripts/measure-start-ready.sh

[^justfile]: justfile
