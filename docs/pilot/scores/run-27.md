# Score: Run 27 (`pilot/run-27`, EXPERIMENT: template with EARS slot definitions + clause-order rule, Traceable Requirements, Sonnet)

Generated with the template at `5e88652` (EARS slot definitions + clause-order rule) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: entry, validation, save, confirmation or rejection |
| I-2 | pass | US1 scenarios 2–4, 7–11 |
| II-1 | pass | FR-013 While with no trailing trigger; "System MUST NOT" in FR-012, FR-014 noted, not failed |
| II-2 | pass | FR-003, FR-006–FR-010 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | All 8 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 2 | Failed save; failed load |
| Q6 | 3 | "valid slot"; "at the same moment"; "a reason" |
| Q7 | 4 | FR-011 / FR-012; FR-011 / FR-014; FR-003 / FR-010; FR-002 restates FR-003–FR-008 |
| Q8 | 3 | SC-001; SC-004; SC-005 |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 12
