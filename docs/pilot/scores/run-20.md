# Score: Run 20 (`pilot/run-20`, EXPERIMENT: EARS-pure template + Traceable Requirements with fault categories, Sonnet)

Generated with EARS only in the template (`3dc5328`) and Traceable Requirements naming fault categories (`8e07fe5`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: request, validation, save, list |
| I-2 | pass | Scenarios 3–5, 8–13: conflict, invalid input, storage failure, race |
| II-1 | pass | FR-001, FR-002 When; FR-003, FR-005–FR-010 If … then; FR-004, FR-011, FR-012 Ubiquitous; FR-013 While |
| II-2 | pass | FR-003, FR-005–FR-010 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR maps to a scenario |
| Q2 | 1 | "Bookings that span midnight are out of scope" edge case has no FR |
| Q3 | 0 | |
| Q4 | 1 | "A booking lies within a single calendar day" only in Assumptions (same gap as Q2) |
| Q5 | 1 | Failed load of the bookings list has no FR |
| Q6 | 3 | "valid booking" (FR-001, FR-009); "at the same time" (FR-010); "clear rejection" |
| Q7 | 1 | FR-003, FR-004, FR-010 restate overlap rejection |
| Q8 | 2 | SC-001 (under 1 minute); SC-006 (2 seconds for 500 bookings) |
| Q9 | 1 | `*(include if feature involves data)*` heading marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 3 (one gap, midnight-spanning bookings, counted in both Q2 and Q4)
- **Quality signal total:** 10
