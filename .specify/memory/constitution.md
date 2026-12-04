# TODO(PROJECT_NAME) Constitution

## Core Principles

### I. Tracer-First Delivery (NON-NEGOTIABLE)

Source: "Tracer Bullets", *The Pragmatic Programmer* (20th Anniversary Ed., Topic 12).

- First feature MUST be a tracer: a thin slice through every layer, end to end
  (e.g. UI → logic → storage → back)
- Tracer code MUST be production quality and MUST be kept; grow it, never throw it away
- Prototypes are throwaway: label them as prototypes; do not merge them as tracer code
- Each feature's P1 user story MUST be its end-to-end tracer path; P2+ stories extend it
- New features MUST extend the existing skeleton; do not build a layer with no consumer
- If a layer must be built in isolation: justify it in the plan's Complexity Tracking
- Measure progress in working end-to-end use cases, not per-layer percentages

**Rationale**: End-to-end feedback exposes requirement and integration gaps early, while
they are cheap to fix. The system stays demonstrable; progress stays measurable.

### II. EARS Requirements

Source: Mavin et al., "Easy Approach to Requirements Syntax" (RE'09).

This principle is the single source of truth for EARS. Templates point here; do not
restate these rules elsewhere.

Patterns (use MUST / MUST NOT, never "shall"):

- Ubiquitous: System MUST <response>
- Event-driven: When <trigger>, System MUST <response>
- State-driven: While <state>, System MUST <response>
- Unwanted behavior: If <trigger>, then System MUST <response>
- Optional feature: Where <feature is enabled>, System MUST <response>
- Complex: While <state>, when <trigger>, System MUST <response>

Rules:

- Each Functional Requirement MUST use one of the patterns above
- Clause order MUST be: While → When/If → System → MUST
- Each FR MUST contain exactly one MUST or MUST NOT, at most one While, at most one When/If
- If an FR needs more clauses: split it
- One When/If clause MAY list alternatives: "If the input is empty or only whitespace, then …"
- One MUST MAY cover several actions: "MUST reject the submission and show a message"
- Subject MUST be the system: "System MUST allow users to …", not "Users MUST be able to …"
- Specs MUST use "System" as the subject; name components only in plan.md and contracts
- Each Edge Case MUST name the case and its FR only, e.g. "Input is empty → FR-004";
  do not restate the outcome
- Use If … then for errors and invalid input; use Ubiquitous, When, or While for permitted
  behavior and normal states
- Each FR MUST trace to at least one Given/When/Then acceptance scenario:
  While → Given, When/If → When, MUST → Then
- If an FR has no trigger (Ubiquitous, While-only): use the action that observes the
  behavior as When, e.g. "When the user opens the page"
- The P1 path MUST have an If … then FR for each failure mode that applies: invalid input,
  failed save or load, unavailable dependency, interrupted action
- If … then FRs for the P1 path MUST ship with P1 (see Principle I)
- Quality attributes (speed, scale, usability) belong in Success Criteria, not in FRs
- Write requirements in US English
- Assumptions MUST NOT define system behavior; behavior goes in FRs
- If a requirement cannot fit a pattern: keep it as-is and justify it in Assumptions;
  if every requirement fits: write nothing about patterns

**Rationale**: Fixed sentence patterns remove ambiguity, force explicit error handling,
and map one-to-one to acceptance tests.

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

**Version**: 1.3.0 | **Ratified**: 2026-12-04 | **Last Amended**: 2026-12-04
