# Score: Run 33 (`pilot/run-33`, template with "System SHALL" + Complex display example, Sonnet)

Generated with the spec template at `896de7e` (branch `ears-shall-keyword`: "System SHALL" plus a Complex example showing state + trigger + display response) on constitution v3.0.0.
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-book-meeting-room/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1 |
| I-2 | pass | Scenarios 2, 5–9 |
| II-1 | pass | FR-011 Complex in order |
| II-2 | pass | FR-002–FR-004, FR-006–FR-008 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 2 | "No minimum or maximum duration"; "single continuous slot within one day" |
| Q5 | 1 | Failed load (read of existing bookings) |
| Q6 | 4 | "valid booking"; "at the same time"; "immediately"; "plain language" |
| Q7 | 1 | FR-009 / FR-010 |
| Q8 | 2 | SC-004; SC-006 |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 3
- **Quality signal total:** 10
