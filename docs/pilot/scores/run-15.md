# Score: Run 15 (`pilot/run-15`, EXPERIMENT: no Principle II, template carries completeness, second domain, Sonnet)

Generated with Principle II removed; template carries EARS completeness guidance (`ec314d8`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0 (with Principle II), for comparability.
Spec path in the tag: `specs/001-book-meeting-room/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 (P1): entry, validation, save, display |
| I-2 | pass | Scenarios 1.4–1.6, 1.9–1.11: invalid input, conflict, failed save, failed load |
| II-1 | pass | FR-001, FR-002 When; FR-003 While; FR-004, FR-007–FR-011 If … then; FR-005, FR-006 Ubiquitous |
| II-2 | pass | FR-004, FR-007–FR-011 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR cites a scenario |
| Q2 | 0 | All 5 edge cases map to an FR (one cites a scenario that tests partial, not full, overlap) |
| Q3 | 0 | |
| Q4 | 1 | "A user sees only their own bookings" only in Assumptions (and SC-005) |
| Q5 | 0 | Invalid input FR-008, FR-009; failed save FR-011; failed load FR-010 |
| Q6 | 4 | "free slot" (FR-001); "at the same time" (FR-007); "the reason" (FR-009); "a reason the user can act on" (SC-004) |
| Q7 | 2 | FR-005 restates FR-004's same-room qualifier; FR-007 special case of FR-004 |
| Q8 | 1 | SC-004 has no objective test |
| Q9 | 1 | `*(include if feature involves data)*` heading marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 1
- **Quality signal total:** 9
- **Top findings:** full traceability and failure-mode coverage without Principle II; vague terms (4); FR-005 and FR-007 overlap FR-004; own-bookings rule only in Assumptions.
