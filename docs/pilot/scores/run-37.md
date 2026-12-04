# Score: Run 37 (`pilot/run-37`, "System SHALL" + Complex display example, constitution v3.0.1, Sonnet)

Generated with the spec template at `896de7e` on constitution v3.0.1 (`1d99e89`, branch `ears-shall-keyword`).
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1 |
| I-2 | pass | Scenarios 2, 5–9 |
| II-1 | pass | FR-012 Complex in order |
| II-2 | pass | FR-002, FR-005–FR-009, FR-013 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 0 | Borderline, not counted: booking length, single time zone |
| Q5 | 0 | Invalid input, conflict, failed write (FR-008), failed read (FR-013), concurrent requests (FR-009) covered |
| Q6 | 3 | "valid" (FR-001); "valid request" (scenario 8); "at the same moment" |
| Q7 | 3 | FR-010 / FR-011; FR-002 / FR-004; FR-009 / FR-002 |
| Q8 | 1 | SC-005 (90% of first-time users) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 0
- **Quality signal total:** 7
