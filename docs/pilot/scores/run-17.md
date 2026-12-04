# Score: Run 17 (`pilot/run-17`, EXPERIMENT: EARS-pure template + Traceable Requirements principle, second domain, Sonnet)

Generated with EARS only in the template (`3dc5328`) and a non-EARS Traceable Requirements principle (`34867ad`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0 (with the EARS Principle II), with the generalized Q5.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: booking, validation, save, list display |
| I-2 | pass | Scenarios 2, 5, 6 (overlap, invalid slot, unknown room) |
| II-1 | pass | FR-001 When; FR-002, FR-005, FR-006, FR-009, FR-010 Ubiquitous; FR-003 While; FR-004, FR-007, FR-008 If … then |
| II-2 | pass | FR-004, FR-007, FR-008 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR maps to a scenario |
| Q2 | 0 | All 6 edge cases cite an FR |
| Q3 | 0 | |
| Q4 | 0 | (borderline, not counted: single time zone; no length or count limits) |
| Q5 | 2 | Failed save; failed load |
| Q6 | 3 | "state the conflict"; "a reason the user can act on" (SC-003); "immediately" (SC-004) |
| Q7 | 3 | FR-002 / FR-009; FR-004 / FR-006; FR-004 / FR-010 |
| Q8 | 3 | SC-001 (under 1 minute); SC-003 (subjective); SC-004 ("immediately") |
| Q9 | 1 | `*(include if feature involves data)*` heading marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 12
- **Not caught by the rubric:** concurrent overlapping requests are not covered at all (no FR, no edge case); runs 11–16 all covered them.
- **Top findings:** full traceability; failed save and failed load still missing (the general fault rule was read as input errors only); overlapping FRs; vague and unmeasurable success criteria.
