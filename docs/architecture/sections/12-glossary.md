---
type: arc42 Section
title: 12 Glossary
description: Terms that the specs and the constitution define, each linked to its definition.
tags: ["12"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution
    resource: ../../../.specify/memory/constitution.md
    title: Constitution
  - id: spec-001
    resource: ../../../specs/001-tasklists-tracer/spec.md
    title: Spec 001, Key Entities
  - id: spec-002
    resource: ../../../specs/002-proved-domain/spec.md
    title: Spec 002, Key Entities
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md
    title: Spec 003, Key Entities
  - id: spec-004
    resource: ../../../specs/004-rust-test-hardening/spec.md
    title: Spec 004, Key Entities
  - id: spec-005
    resource: ../../../specs/005-verus-pilot/spec.md
    title: Spec 005, Key Entities
  - id: spec-006
    resource: ../../../specs/006-arc42-okf-docs/spec.md
    title: Spec 006, definitions
---

Each term below is defined in the file of its last column. The meaning is a short form. Read
the definition for the full text.

| Term                  | Meaning                                                                                                                                       | Defined in                                                               |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Tracer                | A thin slice through every layer, end to end, built first and kept as production code.[^constitution]                                         | [Constitution, Principle I](../../../.specify/memory/constitution.md)    |
| Layer                 | One of the five parts of the system: UI, API, Features, Domain, Repository. Dependencies point inward only.[^constitution]                    | [Constitution, Principle IV](../../../.specify/memory/constitution.md)   |
| Task List             | A named collection of tasks with its own random, unguessable address.[^spec-001]                                                              | [Spec 001, Key Entities](../../../specs/001-tasklists-tracer/spec.md)    |
| Task                  | One item in exactly one task list, with a title, a status, and a position.[^spec-001]                                                         | [Spec 001, Key Entities](../../../specs/001-tasklists-tracer/spec.md)    |
| Remembered List       | One entry in the "Your lists" view of a browser: address, title, and when the list was last created or opened in that browser.[^spec-001]     | [Spec 001, Key Entities](../../../specs/001-tasklists-tracer/spec.md)    |
| Task version          | A counter on a task. A new task starts at the first version. Each accepted status change adds one.[^spec-002]                                 | [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md)       |
| Proved rule           | A precise statement of one domain rule, attached to the code that keeps it. It names its requirement and a planted bug it rejects.[^spec-002] | [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md)       |
| Trusted-list entry    | One assumption the proofs rely on and do not prove. It states why and which test covers it.[^spec-002]                                        | [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md)       |
| Proof check (gate 10) | The CI gate that checks every proved rule against the code.[^spec-002]                                                                        | [Spec 002, Key Entities](../../../specs/002-proved-domain/spec.md)       |
| Failed response       | What a save gets back when it fails: a status, a body, or no response.[^spec-003]                                                             | [Spec 003, Key Entities](../../../specs/003-ui-property-tests/spec.md)   |
| Model                 | A small description of the rules of a component that a model-based test compares with the component after every step.[^spec-003]              | [Spec 003, Key Entities](../../../specs/003-ui-property-tests/spec.md)   |
| Test run              | One call of the test runner over one or more test packages. It starts and owns database containers.[^spec-004]                                | [Spec 004, Key Entities](../../../specs/004-rust-test-hardening/spec.md) |
| Test container        | A database container that a test run starts, labeled as a test container of its package.[^spec-004]                                           | [Spec 004, Key Entities](../../../specs/004-rust-test-hardening/spec.md) |
| Missed fault          | A change to product code that a mutation run reported as not detected or detected only by a timeout.[^spec-004]                               | [Spec 004, Key Entities](../../../specs/004-rust-test-hardening/spec.md) |
| Decode rule           | The byte-by-byte statement that maps a path segment to its decoded bytes.[^spec-005]                                                          | [Spec 005, Key Entities](../../../specs/005-verus-pilot/spec.md)         |
| Readability rule      | The statement that maps a path to readable or unreadable.[^spec-005]                                                                          | [Spec 005, Key Entities](../../../specs/005-verus-pilot/spec.md)         |
| Planted bug           | A saved change that breaks one rule or boundary. The proof check must reject it.[^spec-005]                                                   | [Spec 005, Key Entities](../../../specs/005-verus-pilot/spec.md)         |
| Bundle                | The architecture documentation as one Open Knowledge Format bundle.[^spec-006]                                                                | [Spec 006](../../../specs/006-arc42-okf-docs/spec.md)                    |
| Concept               | One OKF concept: one Markdown file with frontmatter that has a `type`.[^spec-006]                                                             | [Spec 006](../../../specs/006-arc42-okf-docs/spec.md)                    |
| Element               | One arc42 item that a section describes, e.g. a building block or a risk.[^spec-006]                                                          | [Spec 006](../../../specs/006-arc42-okf-docs/spec.md)                    |

Related sections: [introduction and goals](01-introduction-and-goals.md),
[building block view](05-building-block-view.md).

# Glossary term concepts

Each term has its own concept:

- [Bundle](../glossary/bundle.md) - The architecture documentation as one Open Knowledge Format bundle.
- [Check Result](../glossary/check-result.md) - The outcome of a bundle check: a pass, or the list of faults.
- [Concept](../glossary/concept.md) - One OKF concept, a Markdown file with frontmatter that has a type.
- [Decode Rule](../glossary/decode-rule.md) - The byte-by-byte statement that maps a path segment to its decoded bytes.
- [Element](../glossary/element.md) - One arc42 item that a section describes, such as a building block or a risk.
- [Example Test](../glossary/example-test.md) - A test of one stated case, run on unchanged code to pin current behavior before a rewrite.
- [Failed Response](../glossary/failed-response.md) - What a save gets back when it fails: a status, a body, or no response.
- [Graph View](../glossary/graph-view.md) - The nodes and edges of the bundle, for people to explore.
- [Layer](../glossary/layer.md) - One of the five parts of the system: UI, API, Features, Domain, Repository.
- [Link](../glossary/link.md) - A directed, untyped relation from one concept to another.
- [Missed Fault](../glossary/missed-fault.md) - A change to product code that a mutation run did not detect, or detected only by a timeout.
- [Model](../glossary/model.md) - A small description of a component's rules that a model-based test compares with the component.
- [Path](../glossary/path.md) - The path part of a request URL as received, before any decoding.
- [Planted Bug](../glossary/planted-bug.md) - A saved change that breaks one rule or boundary and that the proof check must reject.
- [Proof Check (gate 10)](../glossary/proof-check-gate-10.md) - The CI gate that checks every proved rule against the code.
- [Proved Rule](../glossary/proved-rule.md) - A precise statement of one domain rule, attached to the code that keeps it.
- [Readability Rule](../glossary/readability-rule.md) - The statement that maps a path to readable or unreadable.
- [Remembered List](../glossary/remembered-list.md) - One entry in the Your lists view of a browser: address, title, and last-opened time.
- [Segment](../glossary/segment.md) - A part of the path between two slash characters, or before the first or after the last.
- [Source](../glossary/source.md) - A material that a concept derives from, with a stable id that claims cite.
- [System](../glossary/system.md) - The Tasklists application, or the repository, together with its build and CI checks.
- [Task](../glossary/task.md) - One item in exactly one task list, with a title, a status, and a position.
- [Task List](../glossary/task-list.md) - A named collection of tasks with its own random, unguessable address.
- [Task Version](../glossary/task-version.md) - A counter on a task that starts at the first version and rises with each accepted status change.
- [Test Container](../glossary/test-container.md) - A database container that a test run starts, labeled as a test container of its package.
- [Test Run](../glossary/test-run.md) - One invocation of the test runner over one or more test packages.
- [Tracer](../glossary/tracer.md) - A thin slice through every layer, end to end, built first and kept as production code.
- [Trusted-list entry](../glossary/trusted-list-entry.md) - One assumption that the proofs rely on and do not prove.

[^constitution]: Constitution

[^spec-001]: Spec 001, Key Entities

[^spec-002]: Spec 002, Key Entities

[^spec-003]: Spec 003, Key Entities

[^spec-004]: Spec 004, Key Entities

[^spec-005]: Spec 005, Key Entities

[^spec-006]: Spec 006, definitions
