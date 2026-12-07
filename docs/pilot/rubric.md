# EARS Pilot: Scoring Rubric

Score every run against this rubric.
Score in a fresh session or agent that sees only this rubric and the run's `spec.md`.
Do not show the scorer earlier runs, the pilot log, or earlier reviews.

## A. Constitution compliance (pass/fail)

Check against the constitution version used by the run.
If the input is not a product feature (e.g. test tooling with no user-facing path): score I-1 and I-2 as n/a.

| ID | Check | Result |
|----|-------|--------|
| I-1 | Exactly one P1 story, and it is the end-to-end path: entry → validation → save → display | pass / fail / n/a |
| I-2 | The P1 story includes its error handling | pass / fail / n/a |
| II-1 | Every FR uses one EARS pattern (Ubiquitous, When, While, If … then, Where, Complex) with a named subject and SHALL, clauses in the order While → When/If → subject SHALL | pass / fail (list failing FRs) |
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

## E. Subject signals (runs 39 and later)

| ID | Signal | Count or result | Items |
|----|--------|-----------------|-------|
| S-1 | The spec needs a note to say what "System" (or another generic subject) means | yes / no | |
| S-2 | FRs whose subject is an actor (e.g. the user) instead of the part that responds | | |
| S-3 | FRs with two or more subjects (each needs its own FR) | | |
| S-4 | One component named in different ways across FRs (e.g. "the harness" and "the suite" for one thing) | | |
| S-5 | FRs whose subject does not name the part that responds, in the spec's own terms | | |

## D. Summary

- **Constitution compliance:** n/4 pass, or n/2 when I-1 and I-2 are n/a
- **EARS signal total:** sum of Q1–Q5
- **Quality signal total:** sum of Q1–Q9
- **Subject signal total:** S-2 + S-3 + S-4 + S-5, plus 1 if S-1 is yes
- **Top 3 findings:** one line each
