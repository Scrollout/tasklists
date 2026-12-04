# Score: Run 29 (`pilot/run-29`, template with "System SHALL" keyword, Sonnet)

Generated with the spec template at `5711f31` (branch `ears-shall-keyword`: `5e88652` plus "System MUST" → "System SHALL") on constitution v3.0.0.
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: request → validation → conflict check → storage → confirmation |
| I-2 | pass | US1 scenarios 2, 5–9 |
| II-1 | **fail** | FR-009: "**While** a user has no bookings, System SHALL show an empty-list message when the user views their bookings": trigger after the response |
| II-2 | pass | FR-002, FR-004–FR-007, FR-010 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 0 | Invalid input FR-004, FR-005; failed save FR-006; failed load FR-010; conflict FR-002, FR-007 |
| Q6 | 2 | "valid"; "at the same time" |
| Q7 | 1 | FR-002 / FR-007 |
| Q8 | 1 | SC-005 (90% without help) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 0
- **Quality signal total:** 4
