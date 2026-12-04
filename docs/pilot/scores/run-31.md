# Score: Run 31 (`pilot/run-31`, template with "System SHALL" + Complex display example, Sonnet)

Generated with the spec template at `896de7e` (branch `ears-shall-keyword`: "System SHALL" plus a Complex example showing state + trigger + display response) on constitution v3.0.0.
Scored by a fresh Sonnet agent against the v2.2.0 scoring baseline with "System MUST" replaced by "System SHALL" (rubric II-1 likewise); all other checks unchanged.
Spec path in the tag: `specs/001-book-meeting-room/spec.md`.

## A. Constitution compliance

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only US1 is P1: entry, validation and overlap check, save, display |
| I-2 | pass | Scenarios 2, 5–9 |
| II-1 | pass | FR-010 While → when → System SHALL (labeled State-driven; form is Complex) |
| II-2 | pass | FR-002, FR-004–FR-008 |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 0 | |
| Q2 | 0 | |
| Q3 | 0 | |
| Q4 | 1 | "One time zone shared by all users" |
| Q5 | 1 | Failed load |
| Q6 | 3 | "conflict reason"; "at the same moment"; "valid booking" |
| Q7 | 1 | FR-008 / FR-002, FR-003 |
| Q8 | 2 | SC-001; SC-005 |
| Q9 | 1 | `*(include if feature involves data)*` marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes (scorer marked "mixed" for FR-010 "when"; the spec has **when** in bold, corrected here) |

## D. Summary

- **Constitution compliance:** 4/4
- **EARS signal total (Q1–Q5):** 2
- **Quality signal total:** 9
