# Score: Run 8 (`pilot/run-08`, constitution v2.2.0 + EARS-aligned template)

Scored by a fresh agent with only the rubric, the constitution, and the spec.
Spec path in the tag: `specs/001-add-task-with-title/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1), covering entry, validation, storage, and display |
| I-2 | pass | Scenarios 4–5 (invalid title), 6–7 (save and load failure) |
| II-1 | pass | FR-001, FR-003 Ubiquitous; FR-002, FR-005 When; FR-004, FR-006, FR-007 If … then; FR-008 Complex (While → when) |
| II-2 | pass | FR-004 (invalid input), FR-006 (failed save), FR-007 (failed load) |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR maps to at least one scenario |
| Q2 | 0 | All 7 edge cases cite an FR |
| Q3 | 0 | |
| Q4 | 1 | "No title length limit is enforced" only in Assumptions |
| Q5 | 0 | Invalid input, failed save, failed load all covered |
| Q6 | 3 | "valid title" (FR-002, FR-008, scenarios 6, 10) defined only by negation; "later/returns" (FR-003, scenario 3); "cannot be saved/loaded" (FR-006, FR-007) undefined |
| Q7 | 2 | FR-008 repeats FR-002 plus message clearing; FR-005 (duplicates) already implied by FR-002 |
| Q8 | 2 | SC-005 (95% of first-time users); SC-001 (under 10 seconds, no measurement method) |
| Q9 | 1 | `*(include if feature involves data)*` left in the Key Entities heading |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **Quality signal total:** 9 (8 if SC-001 is not counted, as the run 5–7 scorers did)
- **Top findings:** vague terms ("valid", "later", failure conditions); FR-008 and FR-005 overlap FR-002; SC-005 and SC-001 not measurable in the pilot; title-length decision only in Assumptions.
