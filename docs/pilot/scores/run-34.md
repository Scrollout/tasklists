# Score: Run 34 (`pilot/run-34`, template with "System SHALL" + Complex display example, Sonnet)

Generated with the spec template at `896de7e` (branch `ears-shall-keyword`: "System SHALL" plus a Complex example showing state + trigger + display response) on constitution v3.0.0.
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1 |
| I-2 | pass | Scenarios 2, 5–12 |
| II-1 | pass | FR-012 Complex in order |
| II-2 | pass | FR-002, FR-005–FR-010 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 2 | "One time zone for all users"; "no minimum or maximum slot length" |
| Q5 | 2 | Failed load; unknown room or malformed date/time |
| Q6 | 3 | "valid" (FR-001); "valid booking" (scenario 10); "at the same time" |
| Q7 | 2 | FR-002 / FR-010; FR-004 / FR-002 |
| Q8 | 2 | SC-004; SC-005 |
| Q9 | 1 | EARS HTML comment |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 4 (over the limit of 3)
- **Quality signal total:** 12
