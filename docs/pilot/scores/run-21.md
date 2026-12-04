# Score: Run 21 (`pilot/run-21`, EXPERIMENT: EARS-pure template + Traceable Requirements with fault categories, Sonnet)

Generated with EARS only in the template (`3dc5328`) and Traceable Requirements naming fault categories (`8e07fe5`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | US1 is the only P1: entry → validation → save → display |
| I-2 | pass | US1 S2, S3, S6–S9 |
| II-1 | pass | Borderline: FR-011 While clause ("submitted at the same moment") is an event, not a state |
| II-2 | **fail** | FR-011 rejects a concurrent conflict with While … when, not If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | All 7 edge cases map to FRs |
| Q3 | 0 | |
| Q4 | 1 | "Bookings in the past are not specially handled" only in Assumptions |
| Q5 | 2 | Failed save; failed load |
| Q6 | 3 | "valid/invalid"; "at the same moment"; conflict message content |
| Q7 | 2 | FR-005 / FR-011; FR-005 / FR-010 |
| Q8 | 1 | SC-005 (95% without help) |
| Q9 | 1 | `*(include if feature involves data)*` heading marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | mixed (FR-011 "when" not bold) |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 3
- **Quality signal total:** 10
