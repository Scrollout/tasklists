# Score: Run 24 (`pilot/run-24`, EXPERIMENT: template with EARS slot definitions + Traceable Requirements, Sonnet)

Generated with EARS slot definitions in the template (`3597a2b`) and Traceable Requirements naming fault categories (`8e07fe5`), no EARS in the constitution (branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0, with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: request → validation → stored booking → list |
| I-2 | pass | US1 scenarios 4–14 |
| II-1 | **fail** | FR-003: "**While** the user has no bookings, System MUST show an empty-bookings message when the user views their bookings": trigger after the response |
| II-2 | pass | FR-004, FR-009–FR-015 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 0 | Borderline, not counted: "no limit on booking length or count" |
| Q5 | 0 | Invalid input FR-010–FR-013; failed save FR-014; failed load FR-015; conflict FR-004, FR-009 |
| Q6 | 2 | "valid request"; "at the same moment" |
| Q7 | 2 | FR-005 / FR-006 / FR-008 (and FR-004); FR-009 / FR-004 |
| Q8 | 1 | SC-004 (95% without help) |
| Q9 | 2 | EARS HTML comment; `*(include if feature involves data)*` marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 0
- **Quality signal total:** 7
