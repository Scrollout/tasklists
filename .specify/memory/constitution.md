# TODO(PROJECT_NAME) Constitution

## Core Principles

### I. Tracer-First Delivery (NON-NEGOTIABLE)

Source: "Tracer Bullets", *The Pragmatic Programmer* (20th Anniversary Ed., Topic 12).

- First feature MUST be a tracer: a thin slice through every layer, end to end
  (e.g. UI → logic → storage → back)
- Tracer code MUST be production quality and MUST be kept; grow it, never throw it away
- Prototypes are throwaway: label them as prototypes; do not merge them as tracer code
- Each feature's P1 user story MUST be its end-to-end tracer path, including its error
  handling; P2+ stories extend it
- New features MUST extend the existing skeleton; do not build a layer with no consumer
- If a layer must be built in isolation: justify it in the plan's Complexity Tracking
- Measure progress in working end-to-end use cases, not per-layer percentages

**Rationale**: End-to-end feedback exposes requirement and integration gaps early, while
they are cheap to fix. The system stays demonstrable; progress stays measurable.

### II. EARS Requirements

- Functional Requirements MUST use an EARS pattern: Ubiquitous, When, While, If … then,
  Where, or Complex (While combined with When or If), with "System MUST" in place of
  "the system shall"
- Clauses MUST follow the order: While → When/If → System MUST
- Errors and invalid input MUST be written as If … then requirements
- The P1 path MUST have an If … then requirement for each failure mode that applies:
  invalid input, failed save, failed load
- Each Functional Requirement MUST trace to at least one acceptance scenario
- Each Edge Case decision MUST be covered by a Functional Requirement

**Rationale**: Fixed sentence patterns remove ambiguity and expose missing error handling.
Tracing every requirement to a scenario, and every edge case to a requirement, keeps the
spec testable and leaves no decision without a requirement.

### [PRINCIPLE_3_NAME]
<!-- Example: III. Test-First (NON-NEGOTIABLE) -->
[PRINCIPLE_3_DESCRIPTION]
<!-- Example: TDD mandatory: Tests written → User approved → Tests fail → Then implement; Red-Green-Refactor cycle strictly enforced -->

### [PRINCIPLE_4_NAME]
<!-- Example: IV. Integration Testing -->
[PRINCIPLE_4_DESCRIPTION]
<!-- Example: Focus areas requiring integration tests: New library contract tests, Contract changes, Inter-service communication, Shared schemas -->

### [PRINCIPLE_5_NAME]
<!-- Example: V. Observability, VI. Versioning & Breaking Changes, VII. Simplicity -->
[PRINCIPLE_5_DESCRIPTION]
<!-- Example: Text I/O ensures debuggability; Structured logging required; Or: MAJOR.MINOR.BUILD format; Or: Start simple, YAGNI principles -->

## [SECTION_2_NAME]
<!-- Example: Additional Constraints, Security Requirements, Performance Standards, etc. -->

[SECTION_2_CONTENT]
<!-- Example: Technology stack requirements, compliance standards, deployment policies, etc. -->

## [SECTION_3_NAME]
<!-- Example: Development Workflow, Review Process, Quality Gates, etc. -->

[SECTION_3_CONTENT]
<!-- Example: Code review requirements, testing gates, deployment approval process, etc. -->

## Governance

- This constitution supersedes other project practices. Plans MUST pass the Constitution
  Check in `plan-template.md` before implementation.
- Amendments are made via `/speckit-constitution`, MUST update the version, and MUST
  record changes in the Sync Impact Report.
- Versioning follows semantic versioning: MAJOR for principle removals or redefinitions,
  MINOR for new principles or sections, PATCH for clarifications.
- Reviews of specs, plans, and pull requests MUST verify compliance with the principles above.

**Version**: 2.2.0 | **Ratified**: 2026-12-04 | **Last Amended**: 2026-12-04
