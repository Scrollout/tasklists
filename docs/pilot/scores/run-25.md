# Score: Run 25 (`pilot/run-25`, EXPERIMENT: template with EARS slot definitions + clause-order rule, Traceable Requirements, Sonnet)

Generated with the template at `5e88652` (EARS slot definitions + clause-order rule) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: request → validation and overlap check → stored booking → confirmation or rejection |
| I-2 | pass | US1 scenarios 2–5, 8–11 |
| II-1 | pass | FR-012 is the only While and has no trailing trigger |
| II-2 | pass | FR-003, FR-006–FR-009 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | All 8 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 2 | Failed save; failed load |
| Q6 | 4 | "valid booking"; "at the same moment"; "a reason"; "immediately" (SC-004) |
| Q7 | 2 | FR-010 / FR-011; FR-003 / FR-009 |
| Q8 | 3 | SC-001; SC-004; SC-005 |
| Q9 | 1 | EARS HTML comment |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 12
