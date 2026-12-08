---
okf_version: "0.3"
title: Tasklists architecture (arc42)
description: The architecture of Tasklists in the 12 arc42 sections, each claim with its source. Use it for questions about structure, decisions, and quality goals.
license: LicenseRef-Proprietary
x-tasklists-structure:
  name: arc42
  source: https://github.com/arc42/arc42-template
  license: CC-BY-SA-4.0
  scope: Section names and order only; no arc42 help text is copied.
  record: ../../specs/006-arc42-okf-docs/research.md
---

# Subdirectories

* [building-blocks](building-blocks/index.md) - The building blocks of Tasklists at arc42 level 1 and level 2, with their dependencies.
* [cross-cutting](cross-cutting/index.md) - Rules that apply across building blocks, each with the source that sets it.
* [decisions](decisions/index.md) - Architecture decisions of the feature research records and of the constitution stack table.
* [deployment](deployment/index.md) - The containers, Compose services, CI runner, and image registry that build and run Tasklists.
* [features](features/index.md) - The features of Tasklists, one concept per folder under `specs/`.
* [glossary](glossary/index.md) - Terms that the specs and the constitution define, each linked to its definition.
* [principles](principles/index.md) - The principles of the project constitution, one concept each.
* [quality](quality/index.md) - Quality scenarios for each budget and quality standard, each linked to its definition.
* [risks](risks/index.md) - Known risks and technical debts of Tasklists, each with the file that records it.
* [runtime](runtime/index.md) - Runtime scenarios of Tasklists, traced through the building blocks they pass.
* [sections](sections/index.md) - The 12 arc42 sections of the architecture, in arc42 order.
