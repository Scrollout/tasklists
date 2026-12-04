# Score: Run 18 (`pilot/run-18`, EXPERIMENT: EARS-pure template + Traceable Requirements with fault categories, Sonnet)

Generated with EARS only in the template (`3dc5328`) and Traceable Requirements naming fault categories (`8e07fe5`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: entry → availability check → save → list |
| I-2 | pass | Scenarios 2, 4, 6–11: conflict, invalid input, unknown room, past slot, concurrency, failed save |
| II-1 | **fail** | FR-014: "**While** …, System MUST show … **when** the user opens their bookings": trigger after the response breaks clause order |
| II-2 | pass | FR-003, FR-006–FR-013 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 1 | FR-010 (booking crossing midnight) has no scenario |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 1 | "No fixed slot length or working-hours limit" only in Assumptions |
| Q5 | 0 | Invalid input FR-007; failed save FR-012; failed load FR-013; conflict FR-011 |
| Q6 | 3 | "not valid" (FR-007); "concurrently" (FR-011); "report the failure" (FR-012, FR-013) |
| Q7 | 2 | FR-002 / FR-015; FR-003 / FR-011 |
| Q8 | 2 | SC-005 (90% first attempt); SC-001 (under 1 minute) |
| Q9 | 1 | EARS HTML comment left in the spec |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 10
- **Note:** "System MUST NOT" (FR-005, FR-012, FR-013) not failed by this scorer; run 16's scorer failed it.
