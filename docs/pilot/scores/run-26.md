# Score: Run 26 (`pilot/run-26`, EXPERIMENT: template with EARS slot definitions + clause-order rule, Traceable Requirements, Sonnet)

Generated with the template at `5e88652` (EARS slot definitions + clause-order rule) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: book → validate → save → shown in "my bookings" |
| I-2 | pass | US1 scenarios 2–4, 7–11 |
| II-1 | pass | FR-012 While with no trailing trigger ("in their bookings view" is a location) |
| II-2 | pass | FR-003–FR-008 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | All 9 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 1 | Failed load |
| Q6 | 4 | "valid"; "clear rejection"; "system failure"; "concurrently" / "at the same moment" |
| Q7 | 2 | FR-002 / FR-011; FR-003 / FR-010 |
| Q8 | 2 | SC-001; SC-004 |
| Q9 | 1 | EARS HTML comment |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 1
- **Quality signal total:** 11
