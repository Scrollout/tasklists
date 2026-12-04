# Score: Run 13 (`pilot/run-13`, constitution v2.2.0 + template If conflict example, second domain, Sonnet)

Generated and scored by fresh Sonnet agents. The scorer saw only the rubric, the constitution, and the spec.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: entry, validation, save, "my bookings" display |
| I-2 | pass | Scenarios 3, 6–12: overlap, invalid input, failed save, failed load |
| II-1 | pass | FR-001, FR-002 When; FR-003–FR-012 If … then; FR-013 Complex |
| II-2 | pass | FR-003, FR-006–FR-012; concurrent conflict (FR-010) now If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | Every FR maps to a scenario |
| Q2 | 0 | All 8 edge cases covered |
| Q3 | 2 | FR-004 (accept back-to-back slot) and FR-005 (accept booking in another room) use If … then for normal behavior |
| Q4 | 2 | "No maximum booking length"; "minute precision, single time zone" only in Assumptions |
| Q5 | 0 | Invalid input FR-006, FR-007; failed save FR-008; failed load FR-009 |
| Q6 | 3 | "valid booking request" (scenario 8); "at the same time" (FR-010); "starts in the past" boundary (FR-011) |
| Q7 | 2 | FR-010 subset of FR-003; FR-013 is the empty case of FR-002 |
| Q8 | 1 | SC-004 (95% of users without help) |
| Q9 | 2 | `<!-- EARS (Constitution II). Clause order… -->` comment; `*(include if feature involves data)*` heading marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 4
- **Quality signal total:** 12
- **Top findings:** concurrent conflict fixed (If … then); If … then overused for acceptance (FR-004, FR-005); two decisions only in Assumptions.
