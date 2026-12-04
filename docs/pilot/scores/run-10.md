# Score: Run 10 (`pilot/run-10`, constitution v2.2.0 + EARS-aligned template)

Scored by a fresh agent with only the rubric, the constitution, and the spec.
Spec path in the tag: `specs/001-add-task-title/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1): entry → validation → storage → list display |
| I-2 | pass | Scenarios 5, 6, 7, 10, 11 cover error paths |
| II-1 | pass | FR-001 While; FR-002, FR-007 When; FR-003, FR-008 Ubiquitous; FR-004 Complex (While → when); FR-005, FR-006, FR-009, FR-010 If … then |
| II-2 | pass | FR-005, FR-006, FR-009, FR-010 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR cited by a scenario |
| Q2 | 0 | All 6 edge cases cite an FR |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 0 | Invalid input FR-005, FR-006; failed save FR-009; failed load FR-010 |
| Q6 | 1 | "valid title" (FR-002) not defined inside the FR |
| Q7 | 0 | |
| Q8 | 1 | SC-005 (95% of first-time users) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 0
- **Quality signal total:** 2
- **Top findings:** unmeasurable SC-005; "valid title" undefined in FR-002. No EARS gaps.
