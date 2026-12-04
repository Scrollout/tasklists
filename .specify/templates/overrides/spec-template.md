# Feature Specification: [FEATURE NAME]

**Feature Branch**: `[###-feature-name]`

**Created**: [DATE]

**Status**: Draft

**Input**: User description: "$ARGUMENTS"

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - [Brief Title] (Priority: P1)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently - e.g., "Can be fully tested by [specific action] and delivers [specific value]"]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]
2. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 2 - [Brief Title] (Priority: P2)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 3 - [Brief Title] (Priority: P3)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right edge cases.
  Each edge case MUST map to a Functional Requirement (Constitution II).
-->

- What happens when [boundary condition]?
- How does system handle [error scenario]?

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

<!--
  Write every FR in EARS form (Constitution II). Use MUST / MUST NOT, never "shall".

  Patterns:
  - Ubiquitous:         System MUST <response>
  - Event-driven:       When <trigger>, System MUST <response>
  - State-driven:       While <state>, System MUST <response>
  - Unwanted behavior:  If <trigger>, then System MUST <response>
  - Optional feature:   Where <feature is enabled>, System MUST <response>
  - Complex:            While <state>, when <trigger>, System MUST <response>

  Rules:
  - Clause order: While → When/If → System → MUST
  - One MUST per FR; at most one While and one When/If; if more are needed: split the FR
  - One MUST may cover several actions: "MUST reject the submission and show a message"
  - Subject is the system: "System MUST allow users to …", not "Users MUST be able to …"
  - Always use "System"; name components only in plan.md and contracts
  - Each FR traces to at least one acceptance scenario: While → Given, When/If → When, MUST → Then
  - Each Edge Case maps to an FR; P1-path "If … then" FRs belong to P1
  - Use "If … then" for errors and invalid input; Ubiquitous, When, or While for allowed
    behavior and normal states (e.g. duplicates allowed → Ubiquitous, empty list → While)
  - Quality attributes (speed, scale, usability) go in Success Criteria, not here
  - If a requirement cannot fit a pattern: keep it and justify it in Assumptions
-->

- **FR-001**: System MUST [ubiquitous response, e.g., "store tasks locally"]
- **FR-002**: When [trigger], System MUST [response, e.g., "When the user submits a task, System MUST add it to the task list"]
- **FR-003**: While [state], System MUST [response, e.g., "While offline, System MUST queue changes for sync"]
- **FR-004**: If [unwanted trigger], then System MUST [response, e.g., "If the task title is empty, then System MUST reject the task and show an error"]
- **FR-005**: Where [feature is enabled], System MUST [response, e.g., "Where reminders are enabled, System MUST notify the user at the due time"]

*Example of marking unclear requirements:*

- **FR-006**: When a user signs in, System MUST authenticate them via [NEEDS CLARIFICATION: auth method not specified - email/password, SSO, OAuth?]
- **FR-007**: System MUST retain user data for [NEEDS CLARIFICATION: retention period not specified]

### Key Entities *(include if feature involves data)*

- **[Entity 1]**: [What it represents, key attributes without implementation]
- **[Entity 2]**: [What it represents, relationships to other entities]

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: [Measurable metric, e.g., "Users can complete account creation in under 2 minutes"]
- **SC-002**: [Measurable metric, e.g., "System handles 1000 concurrent users without degradation"]
- **SC-003**: [User satisfaction metric, e.g., "90% of users successfully complete primary task on first attempt"]
- **SC-004**: [Business metric, e.g., "Reduce support tickets related to [X] by 50%"]

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- [Assumption about target users, e.g., "Users have stable internet connectivity"]
- [Assumption about scope boundaries, e.g., "Mobile support is out of scope for v1"]
- [Assumption about data/environment, e.g., "Existing authentication system will be reused"]
- [Dependency on existing system/service, e.g., "Requires access to the existing user profile API"]
