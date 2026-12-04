# Score: Run 38 (`pilot/run-38`, "System SHALL" + Complex display example, constitution v3.0.1, Sonnet)

Generated with the spec template at `896de7e` on constitution v3.0.1 (`1d99e89`, branch `ears-shall-keyword`).
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1 |
| I-2 | pass | Scenarios 2, 5–10 |
| II-1 | pass | FR-003 plain While; all FRs conform |
| II-2 | pass | FR-004, FR-007–FR-013 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 1 | "No minimum or maximum duration or opening hours" |
| Q5 | 0 | Invalid input, overlap, failed save (FR-011), failed load (FR-012), concurrent requests (FR-013) covered |
| Q6 | 4 | "valid booking"; "unreadable"; "at the same moment"; "explain the problem" |
| Q7 | 1 | FR-002 / FR-014 |
| Q8 | 1 | SC-005 (90% of first-time users) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 1
- **Quality signal total:** 7
