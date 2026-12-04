# Score: Run 23 (`pilot/run-23`, EXPERIMENT: template with EARS slot definitions + Traceable Requirements, Sonnet)

Generated with EARS slot definitions in the template (`3597a2b`) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: request → validation → storage → list |
| I-2 | pass | Scenarios 3–5, 8–13 |
| II-1 | **fail** | FR-014: "**While** a user has no bookings, System MUST show an empty-list message when the user opens their bookings": trigger after the response |
| II-2 | pass | FR-003, FR-006–FR-011 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | All 8 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 1 | "Whole-minute times within a single day" only in Assumptions |
| Q5 | 1 | Failed load has no FR |
| Q6 | 5 | "valid"; "clear reason"; "state the reason"; "at the same time"; "immediately" (SC-004) |
| Q7 | 2 | FR-003 / FR-011; FR-003 / FR-005 |
| Q8 | 2 | SC-001 (under 1 minute); SC-005 (95% without help) |
| Q9 | 2 | EARS HTML comment; `*(include if feature involves data)*` marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 13
