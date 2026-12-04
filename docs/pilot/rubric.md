# EARS Pilot: Scoring Rubric

Score every run against this rubric.
Score in a fresh session or agent that sees only this rubric and the run's `spec.md`.
Do not show the scorer earlier runs, the pilot log, or earlier reviews.

## A. Constitution compliance (pass/fail)

Check against the constitution version used by the run.

| ID | Check | Result |
|----|-------|--------|
| I-1 | Exactly one P1 story, and it is the end-to-end path: entry → validation → save → display | pass / fail |
| I-2 | The P1 story includes its error handling | pass / fail |
| II-1 | Every FR uses one EARS pattern (Ubiquitous, When, While, If … then, Where, Complex) with "System SHALL", clauses in the order While → When/If → System SHALL | pass / fail (list failing FRs) |
| II-2 | Every error or invalid-input requirement uses If … then | pass / fail (list failing FRs) |

## B. Quality signals (counts)

Q1–Q5 are EARS signals; their total counts toward the exit criteria.
Q6–Q9 are general quality signals; track them, but they do not block the exit.

| ID | Signal | Count | Items |
|----|--------|-------|-------|
| Q1 | FRs with no acceptance scenario | | |
| Q2 | Edge-case decisions with no FR | | |
| Q3 | If … then used for non-error behavior | | |
| Q4 | System behavior defined only in Assumptions | | |
| Q5 | Faults, failures, or errors that apply to the P1 path with no If … then FR (judge from the feature, e.g. invalid input, failed operations) | | |
| Q6 | Vague or undefined terms in FRs or scenarios (e.g. "valid", "later") | | |
| Q7 | Overlapping or duplicate FRs | | |
| Q8 | Success criteria that cannot be measured in the pilot | | |
| Q9 | Template leftovers (comments, placeholders, example FRs); do not count the core template's `*(mandatory)*` heading markers | | |

## C. Template-state checks (yes/no)

| ID | Check | Result |
|----|-------|--------|
| T-1 | EARS keywords are bold (**When**, **While**, **If** … **then**, **Where**) | yes / no / mixed |

## D. Summary

- **Constitution compliance:** n/4 pass
- **EARS signal total:** sum of Q1–Q5
- **Quality signal total:** sum of Q1–Q9
- **Top 3 findings:** one line each
