# Score: Run 5 (`pilot/run-05`, constitution v2.1.0)

Scored by a fresh agent with only the rubric, the constitution, and the spec.
Q9 normalized after scoring: the scorer counted 3 `*(mandatory)*` heading markers; the rubric now excludes them (raw total 16 → 13).

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1), covering input, validation, storage, and display |
| I-2 | pass | Story text and scenarios 3–4 cover empty and whitespace-only titles |
| II-1 | pass | FR-001, FR-003 When; FR-002, FR-006, FR-007 Ubiquitous; FR-004, FR-005 If … then; FR-008 While |
| II-2 | pass | FR-004, FR-005 use If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 3 | FR-005 (over 200 characters), FR-006 (trimming), FR-008 (empty-list message) have no scenario |
| Q2 | 2 | Duplicate titles allowed; special characters/emoji stored as entered |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 2 | Failed save and failed load have no If … then FR |
| Q6 | 4 | "later returns" (scenario 5, FR-007, SC-003); "without further action" (FR-003); "without help" / "first attempt" (SC-004); "whitespace" undefined (FR-004, FR-006) |
| Q7 | 1 | FR-003 overlaps FR-001 and FR-002 |
| Q8 | 1 | SC-004 (95% of first-time users) needs a user study |
| Q9 | 0 | (raw 3: `*(mandatory)*` markers, now excluded) |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **Quality signal total:** 13
- **Top findings:** no FR for failed save or failed load; length limit, trimming, and empty-list message have no scenario; vague terms and edge cases with no FR.
