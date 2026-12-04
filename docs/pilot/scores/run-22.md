# Score: Run 22 (`pilot/run-22`, EXPERIMENT: template with EARS slot definitions + Traceable Requirements, Sonnet)

Generated with EARS slot definitions in the template (`3597a2b`) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-book-meeting-room/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: entry, validation, save, display |
| I-2 | pass | US1 scenarios 2, 5–10 |
| II-1 | pass | No combined clauses; all FRs fit one pattern |
| II-2 | pass | FR-005, FR-007–FR-013 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | All 6 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 2 | "Minute precision, no min/max duration"; "single shared time zone" only in Assumptions |
| Q5 | 0 | Invalid input FR-007–FR-010; failed save FR-011; failed load FR-013; conflict FR-012 |
| Q6 | 4 | "valid booking"; "a reason"; "concurrently"; "in the past" reference |
| Q7 | 3 | FR-002 / FR-004; FR-005 / FR-012; FR-005 / FR-006 |
| Q8 | 2 | SC-001 (under 1 minute); SC-004 (2 s for 500 bookings) |
| Q9 | 2 | EARS HTML comment; `*(include if feature involves data)*` marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 13
