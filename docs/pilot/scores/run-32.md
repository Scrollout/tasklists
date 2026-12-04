# Score: Run 32 (`pilot/run-32`, template with "System SHALL" + Complex display example, Sonnet)

Generated with the spec template at `896de7e` (branch `ears-shall-keyword`: "System SHALL" plus a Complex example showing state + trigger + display response) on constitution v3.0.0.
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1 |
| I-2 | pass | US1 scenarios 2, 3, 6–11 |
| II-1 | pass | FR-014 Complex in order |
| II-2 | **fail** | FR-012: concurrent conflict rejection written as **When** … System SHALL, not If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 1 | "Any user may book any room" |
| Q5 | 1 | Failed load |
| Q6 | 4 | "malformed"; "system failure"; "at the same time"; "name the conflict" |
| Q7 | 2 | FR-012 / FR-003; FR-002 / FR-013 |
| Q8 | 1 | SC-002 (unbounded) |
| Q9 | 1 | EARS HTML comment |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes (scorer marked "mixed" for FR-014 "when"; the spec has **when** in bold, corrected here) |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 10
