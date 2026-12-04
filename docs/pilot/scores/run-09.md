# Score: Run 9 (`pilot/run-09`, constitution v2.2.0 + EARS-aligned template)

Scored by a fresh agent with only the rubric, the constitution, and the spec.
Spec path in the tag: `specs/001-add-task-title/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1): input → validation → storage → list display |
| I-2 | pass | Scenarios 3, 4, 6, 7, 8, 11 cover errors |
| II-1 | pass | FR-002, FR-003 Ubiquitous; FR-001, FR-004, FR-008 When; FR-005–FR-007, FR-009, FR-010 If … then |
| II-2 | pass | FR-005, FR-006, FR-007, FR-009, FR-010 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR cites a scenario |
| Q2 | 0 | All 7 edge cases map to an FR |
| Q3 | 0 | FR-007 (keep typed text after rejection) counted as error handling |
| Q4 | 0 | |
| Q5 | 0 | Invalid input FR-005, FR-006; failed save FR-009; failed load FR-010 |
| Q6 | 3 | "valid title" (FR-001, scenario 6) undefined where used; "spaces" (FR-004, FR-005, scenario 4) vs "whitespace" (edge case, SC-002); "matches an existing task" (FR-008) has no match rule |
| Q7 | 0 | |
| Q8 | 0 | |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 0
- **Quality signal total:** 3
- **Top findings:** vague terms only: "valid title", "spaces" vs "whitespace", undefined duplicate-match rule.
