# Score: Run 11 (`pilot/run-11`, constitution v2.2.0 + EARS-aligned template, second domain, Sonnet)

Generated and scored by fresh Sonnet agents. The scorer saw only the rubric, the constitution, and the spec.
Spec path in the tag: `specs/001-room-booking/spec.md`.
Input: "Tracer feature: a user can book a meeting room for a time slot and see their bookings. Reject overlapping bookings."

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: input → validation and overlap check → storage → bookings list; Story 2 is P2 |
| I-2 | pass | Overlap, invalid-input, failed-save, failed-load scenarios (1.2, 1.5–1.11) |
| II-1 | pass | FR-001, FR-010 When; FR-002, FR-005–FR-008, FR-012 If … then; FR-003, FR-004 Ubiquitous; FR-009 While; FR-011 Complex |
| II-2 | **fail** | FR-009 rejects the second of two simultaneous conflicting requests, written as **While** instead of **If** … **then** |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR cites scenarios |
| Q2 | 0 | Every edge case maps to an FR |
| Q3 | 0 | |
| Q4 | 1 | "No minimum slot granularity is enforced" only in Assumptions |
| Q5 | 0 | Invalid input FR-005–FR-007; failed save FR-008; failed load FR-012 |
| Q6 | 2 | "valid booking" (FR-008, scenario 1.9); "at the same time" (FR-009, scenario 1.10) has no window |
| Q7 | 2 | FR-004 repeats the "same room" condition of FR-001/FR-002; FR-009 overlaps FR-002 |
| Q8 | 1 | SC-005 (90% of first-time users) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 3/4 (II-2 fails)
- **EARS signal total (Q1–Q5):** 1
- **Quality signal total:** 6
- **Top findings:** concurrent-conflict rejection written as While (FR-009); vague "valid booking" and "same time"; FR-004 and FR-009 overlap FR-002.
