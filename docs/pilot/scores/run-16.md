# Score: Run 16 (`pilot/run-16`, EXPERIMENT: no Principle II, EARS-pure template, second domain, Sonnet)

Generated with Principle II removed; EARS-pure template (`3dc5328`, branch `pilot-exp-no-ears`).
Scored by a fresh Sonnet agent against constitution v2.2.0 (with Principle II), with the generalized Q5.
Spec path in the tag: `specs/001-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: request → rule check → store → shown back |
| I-2 | pass | Overlap rejection in P1 (scenario 2); other invalid inputs only in edge cases |
| II-1 | **fail** | FR-009 uses "System MUST NOT" (constitution says "System MUST"; literal reading) |
| II-2 | **fail** | FR-011 concurrent-conflict rejection written as Complex (While … when), not If … then |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 5 | FR-001, FR-006, FR-007, FR-008, FR-011 have no scenario |
| Q2 | 0 | All 5 edge cases map to an FR |
| Q3 | 0 | |
| Q4 | 2 | Single-day, single-time-zone slots; "any user may book any room" |
| Q5 | 2 | Failed save; failed load |
| Q6 | 4 | "valid time slot"; "in progress"; "clear message"; "confirm it" |
| Q7 | 2 | FR-003 and FR-012; FR-005 and FR-010 |
| Q8 | 3 | SC-001 (under 1 minute); SC-002 (2 seconds); SC-004 (95% of users) |
| Q9 | 1 | `*(include if feature involves data)*` heading marker |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 2/4
- **EARS signal total (Q1–Q5):** 9
- **Quality signal total:** 19
- **Pure-EARS reading:** both A fails come from project rules, not EARS: EARS does not forbid "shall not", and a Complex While/When requirement for a concurrent request is valid EARS. Only v2.2.0 requires If … then for errors.
- **Scorer variance:** Q8 counted timing criteria (SC-001, SC-002) that earlier scorers did not count.
