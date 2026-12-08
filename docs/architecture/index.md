---
okf_version: "0.3"
title: Tasklists architecture (arc42)
description: The architecture of Tasklists in the 12 arc42 sections, each claim with its source, for questions about structure, decisions, and quality goals.
license: LicenseRef-Proprietary
---

# Sections

- [01 Introduction and Goals](sections/01-introduction-and-goals.md) - Purpose, scope, quality goals, and stakeholders of Tasklists.
- [02 Architecture Constraints](sections/02-architecture-constraints.md) - Technical and organizational constraints that bound the design of Tasklists.
- [03 Context and Scope](sections/03-context-and-scope.md) - The neighbors of Tasklists and the data it exchanges with them.
- [04 Solution Strategy](sections/04-solution-strategy.md) - The core decisions that shape how Tasklists is built and the principles that enforce them.
- [05 Building Block View](sections/05-building-block-view.md) - The level 1 building blocks of Tasklists and the direction of their dependencies.
- [06 Runtime View](sections/06-runtime-view.md) - The main runtime scenarios of Tasklists, traced through the UI, API, features, and repository.
- [07 Deployment View](sections/07-deployment-view.md) - The containers, Compose services, CI jobs, and image registry that run and build Tasklists.
- [08 Cross-cutting Concepts](sections/08-cross-cutting-concepts.md) - The rules that apply across building blocks, each with the source that sets it.
- [09 Architecture Decisions](sections/09-architecture-decisions.md) - Where the project records its architecture decisions, with the topic of each record.
- [10 Quality Requirements](sections/10-quality-requirements.md) - Quality goals of Tasklists with the place that defines each measure and the check that enforces it.
- [11 Risks and Technical Debts](sections/11-risks-and-technical-debts.md) - Known risks and technical debts of Tasklists with their effect and the file that records each one.
- [12 Glossary](sections/12-glossary.md) - Terms that the specs and the constitution define, each linked to its definition.

# About this bundle

The section names and their order come from the
[arc42 template](https://github.com/arc42/arc42-template) (commit `b062033`), licensed under
CC BY-SA 4.0. This bundle uses only that structure. It does not copy the arc42 help text.

The bundle is an [Open Knowledge Format](https://github.com/open-knowledge-format/open-knowledge-format)
bundle. The [log](log.md) records its changes.
