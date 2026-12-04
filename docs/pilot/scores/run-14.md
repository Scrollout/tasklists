# Score: Run 14 (`pilot/run-14`, EXPERIMENT: constitution without Principle II + template If conflict example, second domain, Sonnet)

Generated with Principle II removed (`aef2b0e`, branch `pilot-exp-no-ears`); template with If conflict example (`bfb6b24`).
Scored by a fresh Sonnet agent against constitution v2.2.0 (with Principle II), for comparability.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: book → validate → store → list |
| I-2 | pass | P1 scenario 2 covers overlap; other invalid inputs only in Edge Cases and FRs |
| II-1 | pass | FR-001, FR-005, FR-011 Ubiquitous; FR-002, FR-003 When; FR-004, FR-006–FR-009 If … then; FR-010 Complex |
| II-2 | pass | FR-004, FR-006–FR-009; concurrent conflict (FR-008) is If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 4 | FR-006 (end ≤ start), FR-007 (past slot), FR-008 (concurrent), FR-009 (unknown room) have no scenario |
| Q2 | 0 | Every edge case maps to an FR |
| Q3 | 0 | No If … then for normal behavior |
| Q4 | 1 | "A user may hold overlapping bookings in different rooms" only in Assumptions |
| Q5 | 2 | Failed save; failed load |
| Q6 | 3 | "valid booking" / "free slot" (FR-002); "at the same time" (FR-008); "state why" content undefined |
| Q7 | 2 | FR-001 and FR-002; FR-003 and FR-011 |
| Q8 | 1 | SC-004 (95% of users without help) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | mixed (FR-010 second keyword "when" not bold) |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 7
- **Quality signal total:** 13
- **Top findings:** EARS form correct (incl. conflict as If … then, no If overuse); 4 FRs with no scenario; no failed-save or failed-load FR.
