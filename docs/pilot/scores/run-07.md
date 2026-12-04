# Score: Run 7 (`pilot/run-07`, constitution v2.1.0 + bold-keyword template) [invalid run]

Scored by a fresh agent with only the rubric, the constitution, and the spec.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1), covering entry, validation, saving, and display |
| I-2 | pass | Scenarios 3–4 cover empty and whitespace-only titles; over-length and save failure only in Edge Cases |
| II-1 | pass | FR-001, FR-002 When; FR-003, FR-004 Ubiquitous; FR-005 While; FR-006–FR-008 If … then |
| II-2 | pass | FR-006, FR-007, FR-008 use If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 4 | FR-001 (trimming of a valid title), FR-005 (empty-list message), FR-007 (200-character limit), FR-008 (save failure) have no scenario |
| Q2 | 1 | Duplicate titles allowed (only in Key Entities "not unique") |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 1 | Failed load has no If … then FR |
| Q6 | 2 | "whitespace" undefined (FR-001, scenario 4); "cannot be saved" (FR-008) |
| Q7 | 1 | FR-002 ("end of the task list") overlaps FR-003 ("oldest first") |
| Q8 | 1 | SC-004 (90% of first-time users) |
| Q9 | 1 | `<!-- Use EARS patterns (Constitution II). -->` comment |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **Quality signal total:** 11
- **Top findings:** four FRs have no scenario; no failed-load FR, vague "whitespace" and "cannot be saved"; duplicate titles with no FR, unmeasurable SC-004, template comment left.
