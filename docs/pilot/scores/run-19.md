# Score: Run 19 (`pilot/run-19`, EXPERIMENT: EARS-pure template + Traceable Requirements with fault categories, Sonnet)

Generated with EARS only in the template (`3dc5328`) and Traceable Requirements naming fault categories (`8e07fe5`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: request, validation, conflict check, storage, list |
| I-2 | pass | US1 scenarios 3–5, 8–14 |
| II-1 | pass | All FRs fit; FR-005 has a trailing "MUST NOT" clause (noted, not failed) |
| II-2 | pass | FR-003, FR-006–FR-012 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR maps to a scenario |
| Q2 | 0 | All 6 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 1 | "No minimum or maximum duration" only in Assumptions |
| Q5 | 1 | Failed load has no FR; FR-011 ("fails for any reason → bookings unchanged") only partly covers failed save |
| Q6 | 5 | "valid" (FR-001); "unreadable" (FR-008); "at the same time" (FR-010); "for any reason" (FR-011); "clear reason" |
| Q7 | 2 | FR-011 repeats the "save nothing" clauses; FR-010 overlaps FR-003 |
| Q8 | 1 | SC-004 (95% without help) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 10
