# Score: Run 6 (`pilot/run-06`, constitution v2.1.0 + bold-keyword template) [invalid run]

Scored by a fresh agent with only the rubric, the constitution, and the spec.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1), covering entry, validation, saving, and display |
| I-2 | pass | Scenarios 3–4 (empty/whitespace) and 6 (save failure) |
| II-1 | pass | FR-001, FR-002 When; FR-006 While; FR-007–FR-009 If … then; FR-003–FR-005 Ubiquitous |
| II-2 | pass | FR-007, FR-008, FR-009 use If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 3 | FR-004 (trimming), FR-006 (empty-list message), FR-008 (200-character limit) have no scenario |
| Q2 | 2 | Duplicate titles allowed; special characters/emoji saved as entered |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 1 | Failed load has no If … then FR |
| Q6 | 3 | "valid title" (FR-001, FR-009) undefined; "later" (FR-005, scenario 5, SC-003); "cannot be saved" (FR-009, scenario 6) |
| Q7 | 2 | FR-001 and FR-003 both define end-of-list order; FR-002 and FR-003 both define showing tasks |
| Q8 | 1 | SC-005 (95% of first-time users) |
| Q9 | 1 | `<!-- Use EARS patterns (Constitution II). -->` comment |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **Quality signal total:** 13
- **Top findings:** trimming, empty-list message, and length limit have no scenario; duplicate-title and emoji edge cases with no FR, no failed-load FR; vague terms and unmeasurable SC-005.
