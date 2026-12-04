# Score: Run 30 (`pilot/run-30`, template with "System SHALL" keyword, Sonnet)

Generated with the spec template at `5711f31` (branch `ears-shall-keyword`: `5e88652` plus "System MUST" → "System SHALL") on constitution v3.0.0.
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: entry, validation, save, confirmation |
| I-2 | pass | US1 scenarios 2, 5–11 |
| II-1 | **fail** | FR-011: "**While** a user has no bookings, System SHALL show an empty-list message when the user views their bookings": trigger after the response; "System SHALL NOT" (FR-013) noted, not failed |
| II-2 | pass | FR-002, FR-005–FR-009, FR-012 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 2 | "Single, consistent time zone"; "no limits on booking length or advance notice" |
| Q5 | 1 | Unknown room / malformed time has no FR |
| Q6 | 3 | "valid"; "at the same moment"; "failure message" |
| Q7 | 2 | FR-004 / FR-002; FR-013 / FR-010 and rejection FRs |
| Q8 | 1 | SC-005 (90% without help) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 3/4
- **EARS signal total (Q1–Q5):** 3
- **Quality signal total:** 9
