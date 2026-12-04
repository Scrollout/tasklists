# Score: Run 28 (`pilot/run-28`, EXPERIMENT: passing setup on second input, task list, Sonnet)

Generated with the template at `5e88652` (EARS slot definitions + clause-order rule) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Input: "Tracer feature: a user can add a task with a title and see it in the task list. Reject empty titles." (runs 1–10 input).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-add-task-title/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1): input → validation → storage → list display |
| I-2 | pass | Scenarios 4, 5, 6, 8 |
| II-1 | pass | FR-001, FR-008 Ubiquitous; FR-002 While; FR-003 When; FR-004–FR-007 If … then |
| II-2 | pass | FR-004, FR-005, FR-007 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 1 | FR-006: duplicate title accepted, written as If … then |
| Q4 | 0 | |
| Q5 | 1 | Failed load of the task list |
| Q6 | 3 | "valid title"; "later" (scenario 9); "cannot be saved" |
| Q7 | 0 | |
| Q8 | 1 | SC-004 (95% first attempt without help) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 6
