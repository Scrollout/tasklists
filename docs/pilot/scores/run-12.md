# Score: Run 12 (`pilot/run-12`, EXPERIMENT: constitution without Principle II, second domain, Sonnet)

Generated with Principle II (EARS) removed from the constitution; template override unchanged.
Scored by a fresh Sonnet agent against constitution v2.2.0 (with Principle II), for comparability with run 11.
Spec path in the tag: `specs/001-meeting-room-booking/spec.md`.

## A. Constitution compliance (v2.2.0)

| ID | Result | Notes |
|----|--------|-------|
| I-1 | pass | Only User Story 1 is P1: request → validation → storage → visible result |
| I-2 | pass | Scenarios 2 (overlap) and 5 (invalid range) |
| II-1 | **fail** | FR-004: condition after "System MUST"; second requirement joined by a semicolon without "System" (see scorer-variance note) |
| II-2 | **fail** | FR-011: concurrent-conflict handling written as **While**, not **If** … **then** |

## B. Quality signals

| ID | Count | Items |
|----|-------|-------|
| Q1 | 3 | FR-007 (past start), FR-008 (missing fields), FR-011 (concurrent requests) have no scenario |
| Q2 | 1 | "Booking spanning midnight is rejected" has no FR |
| Q3 | 0 | |
| Q4 | 2 | "Any signed-in user may book any room"; "whole-minute granularity, no maximum duration" |
| Q5 | 2 | Failed save; failed load |
| Q6 | 4 | "clear message"; "nearly the same moment"; "empty-state message" content; "in the past" reference |
| Q7 | 2 | FR-003, FR-004, FR-011 restate overlap rejection; FR-002 and FR-009 both define the bookings list |
| Q8 | 1 | SC-004 (95% of users without assistance) |
| Q9 | 0 | |

## C. Template-state checks

| ID | Result |
|----|--------|
| T-1 | yes |

## D. Summary

- **Constitution compliance:** 2/4
- **EARS signal total (Q1–Q5):** 8
- **Quality signal total:** 15
- **Scorer-variance note:** run 11 FR-003 has nearly the same definitional form as run 12 FR-004 ("System MUST treat two slots as overlapping only if …; slots that touch … do not overlap") and was scored as passing II-1. The II-1 fail here is partly scorer variance.
