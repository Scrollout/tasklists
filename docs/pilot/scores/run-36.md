# Score: Run 36 (`pilot/run-36`, "System SHALL" + Complex display example, constitution v3.0.1, Sonnet)

Generated with the spec template at `896de7e` on constitution v3.0.1 (`1d99e89`, branch `ears-shall-keyword`).
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-book-meeting-room/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: input, booking rules, storage, list |
| I-2 | pass | Scenarios 2, 5–10 |
| II-1 | pass | All FRs conform; FR-003 plain While; FR-009 has two SHALL clauses in one Ubiquitous FR |
| II-2 | pass | FR-004–FR-008, FR-011, FR-012 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 0 | |
| Q5 | 0 | Invalid input, overlap, failed save (FR-007), failed load (FR-008) covered |
| Q6 | 2 | "valid" / "invalid"; "show the reason" / "an error" |
| Q7 | 1 | FR-006 "invalid" overlaps FR-005, FR-011, FR-012 |
| Q8 | 1 | SC-004 (95% of users) |
| Q9 | 1 | `*(include if feature involves data)*` marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 0
- **Quality signal total:** 5
- **Not counted by the rubric:** no FR for concurrent conflicting requests. Constitution v3.0.1 names "conflicting requests"; the v2.2.0 baseline Q5 list does not.
