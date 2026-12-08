---
type: arc42 Section
title: 03 Context and Scope
description: The neighbors of Tasklists and the data it exchanges with them.
tags: ["03"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T12:00:30Z" }
sources:
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Feature 001 specification
  - id: openapi
    resource: ../../../openapi/openapi.yaml
    title: OpenAPI document
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, stack table
  - id: constitution-viii
    resource: ../../../.specify/memory/constitution.md#viii-container-native-operations
    title: Constitution, Principle VIII
  - id: compose
    resource: ../../../compose.yaml
    title: compose.yaml
  - id: ci
    resource: ../../../.github/workflows/ci.yml
    title: CI workflow
---

# Business context

| Neighbor    | Direction                            | Data                                                                                  |
| ----------- | ------------------------------------ | ------------------------------------------------------------------------------------- |
| User        | In: requests. Out: pages             | List titles, task titles, task status, and the list address.[^spec-001]               |
| Other users | In and out, through the list address | A user shares a list by its address. Another user opens it and adds tasks.[^spec-001] |

The system has no accounts and no sign-in.[^spec-001]

# Technical context

| Neighbor              | Direction               | Data                                                                                                                                                                                                                                                                                 |
| --------------------- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Browser               | In: HTTP. Out: UI, JSON | One origin serves the static UI bundle and the API, at the "UI hosting" paths of the [stack table](../../../.specify/memory/constitution.md#technology-stack--engineering-standards).[^constitution-stack]                                                                           |
| API clients           | In: HTTP. Out: JSON     | Lists, tasks, task status, and health. The paths are in the OpenAPI document.[^openapi]                                                                                                                                                                                              |
| PostgreSQL            | Out: SQL. In: rows      | Lists and tasks. The `db` service of `compose.yaml` runs it.[^compose]                                                                                                                                                                                                               |
| Metrics scraper       | In: HTTP. Out: metrics  | Prometheus metrics at the path that [Principle VIII](../../../.specify/memory/constitution.md#viii-container-native-operations) names.[^constitution-viii]                                                                                                                           |
| Health probes         | In: HTTP. Out: status   | A liveness path and a readiness path, as [Principle VIII](../../../.specify/memory/constitution.md#viii-container-native-operations) names them and the [OpenAPI document](../../../openapi/openapi.yaml) defines them. Readiness checks the database.[^constitution-viii][^openapi] |
| CI and image registry | Out: image. In: pull    | The API image, tagged with the commit hash.[^ci]                                                                                                                                                                                                                                     |

The `api` service of `compose.yaml` runs the API process.[^compose]
The operations are listed in [the OpenAPI document](../../../openapi/openapi.yaml).
Related: [building block view](05-building-block-view.md) and [deployment view](07-deployment-view.md).

[^spec-001]: Feature 001 specification

[^openapi]: OpenAPI document

[^constitution-stack]: Constitution, stack table

[^constitution-viii]: Constitution, Principle VIII

[^compose]: compose.yaml

[^ci]: CI workflow
