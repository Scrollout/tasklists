# EARS Pilot Log

## Scope

- **Goal:** Find a clean, simple, reliable way to adopt the EARS methodology.
- **Fixed:** Principle I (Tracer-First) stays as is; specs must still comply with it.
- **Under test:** how EARS is expressed in `.specify/memory/constitution.md` (Principle II) and `.specify/templates/overrides/spec-template.md`; not the spec itself.
- **Fixed input:** "Tracer feature: a user can add a task with a title and see it in the task list. Reject empty titles."
- **Stage:** `/speckit-specify` only.
- **Amendment branch:** `constitution-v1.1.0`. `main` stays untouched.
- **Exit criteria:**
  - **Reliable:** 3 valid runs in a row on the same inputs, each with all constitution checks passing (rubric section A) and an EARS signal total (Q1–Q5) of 3 or less. General quality signals (Q6–Q9) are tracked but do not block the exit.
  - **Simple:** Principle II has at most 6 rules (v2.2.0: 6).
  - **Optional:** one passing run on a second input from a different domain.

## Rules

- Do not hand-edit generated specs. Fix problems through constitution or template amendments, then run again.
- Commit all inputs (constitution, template) before a run. A run on uncommitted inputs is not reproducible.
- Start every run in a fresh session (`/clear`).
- Do not let the generating session read earlier outputs, this log, or earlier reviews.
- Do not reference this log or `rubric.md` from auto-loaded files (AGENTS.md, CLAUDE.md, constitution, templates).
- Score with [rubric.md](rubric.md) in a separate fresh session or agent; save the sheet in `scores/run-NN.md`.

## Run procedure

1. On `constitution-v1.1.0`: commit the amendment under test.
2. Run `/clear`, then `/speckit-specify <fixed input>`.
3. On the pilot branch: commit the output unchanged → `pilot: run N output (constitution vX.Y.Z)`.
4. Tag it: `git tag -a pilot/run-NN -m "<inputs, notes>"`.
5. Score it with the rubric in a fresh session; add the scores here.
6. Record findings and the action taken.
7. If amending: reference the run, e.g. `docs: amend constitution to v2.2.0 (traceability, from pilot run 8)`.
8. Return to `constitution-v1.1.0` and delete the pilot branch; the tag keeps the output.

Compare runs: `git diff pilot/run-05 pilot/run-06 -- specs/`

## Runs

Runs 1–5 are reconstructed from the git reflog and commit messages; their numbering is approximate.
Runs 8–10 were generated and scored by Opus agents; runs 11–38 by Sonnet agents.

| Run | Date | Constitution | Template | Tag | Valid | A (n/4) | EARS Q (Q1–Q5) | Q total | Action |
|-----|------|--------------|----------|-----|-------|---------|----------------|---------|--------|
| 1 | 2026-12-04 | v1.1.0 (`6f85a03`) | v1.1.0 override | — (output lost) | yes | — | — | — | v1.2.0 (`8a97010`) |
| 2 | 2026-12-04 | v1.2.0 / v1.2.1 | committed | — (output lost) | yes | — | — | — | v1.3.0 (`efcf191`) |
| 3 | 2026-12-04 | v1.3.0 (`efcf191`) | committed | — (output lost) | yes | — | — | — | v2.0.0 (`aeef081`) |
| 4 | 2026-12-04 | v2.0.0 (`aeef081`) | committed | — (output lost) | yes | — | — | — | v2.1.0 (`065ff72`) |
| 5 | 2026-12-04 | v2.1.0 (`ce7a32c`) | unknown | `pilot/run-05` | unclear | 4/4 | 7 | 13 | v2.1.1 (`796de7b`), then reverted |
| 6 | 2026-12-04 | v2.1.0 (`ce7a32c`) | + bold keywords (uncommitted) | `pilot/run-06` | no | 4/4 | 6 | 13 | none |
| 7 | 2026-12-04 | v2.1.0 (`ce7a32c`) | + bold keywords (uncommitted) | `pilot/run-07` | no | 4/4 | 6 | 11 | none |
| 8 | 2026-12-04 | v2.2.0 (`cbddfd6`) | EARS-aligned (`cbddfd6`) | `pilot/run-08` | yes (agent-run) | 4/4 | 1 | 9 | none |
| 9 | 2026-12-04 | v2.2.0 (`cbddfd6`) | EARS-aligned (`cbddfd6`) | `pilot/run-09` | yes (agent-run) | 4/4 | 0 | 3 | none |
| 10 | 2026-12-04 | v2.2.0 (`cbddfd6`) | EARS-aligned (`cbddfd6`) | `pilot/run-10` | yes (agent-run) | 4/4 | 0 | 2 | none |
| 11 | 2026-12-04 | v2.2.0 (`cbddfd6`) | EARS-aligned (`cbddfd6`) | `pilot/run-11` | yes (agent-run, Sonnet, second domain) | 3/4 | 1 | 6 | none yet |
| 12 | 2026-12-04 | v2.2.0 **without Principle II** (`813c454`, experiment) | EARS-aligned (unchanged) | `pilot/run-12` | yes (agent-run, Sonnet, second domain) | 2/4 | 8 | 15 | none (experiment) |
| 13 | 2026-12-04 | v2.2.0 (`cbddfd6`) | + If conflict example (`bfb6b24`) | `pilot/run-13` | yes (agent-run, Sonnet, second domain) | 4/4 | 4 | 12 | none yet |
| 14 | 2026-12-04 | **without Principle II** (`aef2b0e`, `pilot-exp-no-ears`) | + If conflict example (`bfb6b24`) | `pilot/run-14` | yes (agent-run, Sonnet, second domain) | 4/4 | 7 | 13 | none yet |
| 15 | 2026-12-04 | **without Principle II** (`pilot-exp-no-ears`) | carries completeness (`ec314d8`) | `pilot/run-15` | yes (agent-run, Sonnet, second domain) | 4/4 | 1 | 9 | none yet |
| 16 | 2026-12-04 | **without Principle II** (`pilot-exp-no-ears`) | EARS-pure (`3dc5328`) | `pilot/run-16` | yes (agent-run, Sonnet, second domain) | 2/4 | 9 | 19 | none yet |
| 17 | 2026-12-04 | Traceable Requirements, no EARS (`34867ad`, `pilot-exp-no-ears`) | EARS-pure (`3dc5328`) | `pilot/run-17` | yes (agent-run, Sonnet, second domain) | 4/4 | 2 | 12 | none yet |
| 18 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS-pure (`3dc5328`) | `pilot/run-18` | yes (agent-run, Sonnet, second domain) | 3/4 | 2 | 10 | none yet |
| 19 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS-pure (`3dc5328`) | `pilot/run-19` | yes (agent-run, Sonnet, second domain) | 4/4 | 2 | 10 | none yet |
| 20 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS-pure (`3dc5328`) | `pilot/run-20` | yes (agent-run, Sonnet, second domain) | 4/4 | 3 | 10 | none yet |
| 21 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS-pure (`3dc5328`) | `pilot/run-21` | yes (agent-run, Sonnet, second domain) | 3/4 | 3 | 10 | none yet |
| 22 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS slot definitions (`3597a2b`) | `pilot/run-22` | yes (agent-run, Sonnet, second domain) | 4/4 | 2 | 13 | none yet |
| 23 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS slot definitions (`3597a2b`) | `pilot/run-23` | yes (agent-run, Sonnet, second domain) | 3/4 | 2 | 13 | none yet |
| 24 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | EARS slot definitions (`3597a2b`) | `pilot/run-24` | yes (agent-run, Sonnet, second domain) | 3/4 | 0 | 7 | none yet |
| 25 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | slot definitions + clause-order rule (`5e88652`) | `pilot/run-25` | yes (agent-run, Sonnet, second domain) | 4/4 | 2 | 12 | none yet |
| 26 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | slot definitions + clause-order rule (`5e88652`) | `pilot/run-26` | yes (agent-run, Sonnet, second domain) | 4/4 | 1 | 11 | none yet |
| 27 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | slot definitions + clause-order rule (`5e88652`) | `pilot/run-27` | yes (agent-run, Sonnet, second domain) | 4/4 | 2 | 12 | none yet |
| 28 | 2026-12-04 | Traceable Requirements + fault categories, no EARS (`8e07fe5`) | slot definitions + clause-order rule (`5e88652`) | `pilot/run-28` | yes (agent-run, Sonnet, task-list input) | 4/4 | 2 | 6 | none yet |
| 29 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" (`5711f31`, `ears-shall-keyword`) | `pilot/run-29` | yes (agent-run, Sonnet, second domain) | 3/4 | 0 | 4 | none yet |
| 30 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" (`5711f31`, `ears-shall-keyword`) | `pilot/run-30` | yes (agent-run, Sonnet, second domain) | 3/4 | 3 | 9 | none yet |
| 31 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-31` | yes (agent-run, Sonnet, second domain) | 4/4 | 2 | 9 | none yet |
| 32 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-32` | yes (agent-run, Sonnet, second domain) | 3/4 | 2 | 10 | none yet |
| 33 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-33` | yes (agent-run, Sonnet, second domain) | 4/4 | 3 | 10 | none yet |
| 34 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-34` | yes (agent-run, Sonnet, second domain) | 4/4 | 4 | 12 | none yet |
| 35 | 2026-12-04 | v3.0.0 Traceable Requirements | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-35` | yes (agent-run, Sonnet, second domain) | 4/4 | 4 | 13 | none yet |
| 36 | 2026-12-04 | v3.0.1 Traceable Requirements (`1d99e89`) | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-36` | yes (agent-run, Sonnet, second domain) | 4/4 | 0 | 5 | none yet |
| 37 | 2026-12-04 | v3.0.1 Traceable Requirements (`1d99e89`) | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-37` | yes (agent-run, Sonnet, second domain) | 4/4 | 0 | 7 | none yet |
| 38 | 2026-12-04 | v3.0.1 Traceable Requirements (`1d99e89`) | "System SHALL" + Complex display example (`896de7e`) | `pilot/run-38` | yes (agent-run, Sonnet, second domain) | 4/4 | 1 | 7 | none yet |

## Run notes

### Runs 1–4

Findings recorded only in amendment commit messages:

- **Run 1 → v1.2.0:** one MUST may cover several actions; edge cases map to any FR; If … then only for errors and invalid input; specs always use "System".
- **Run 2 → v1.3.0:** If … then FR required for each P1 failure mode; no system behavior in Assumptions; trigger-less FRs map to scenarios via the observing action; alternatives allowed in one clause; edge cases name case and FR only; neutral-domain template examples.
- **Run 3 → v2.0.0:** EARS principle redesigned. The v1.3.0 traceability rules (FR → scenario, edge case → FR, no behavior in Assumptions) were removed.
- **Run 4 → v2.1.0:** P1 story includes error handling.

### Run 5

- **Inputs:** constitution v2.1.0. The spec uses bold EARS keywords, which the committed template did not have; template state at generation is unknown.
- **Validity:** unclear. Generated in the same session as runs 1–4.
- **Action:** v2.1.1 (EARS clause meanings, bold keywords) committed, then the constitution part was reverted; the bold-keyword template change was kept uncommitted.

### Run 6

- **Invalid:** the generating session read the run 5 spec before writing.
- **Review findings (unscored):**
  - FRs with no acceptance scenario: trimming, empty-list message, length limit.
  - Edge-case decisions with no FR: duplicate titles, special characters.
  - "Returns later" undefined for persistence.
  - Unmeasurable success criterion: "95% of first-time users".
  - Template comment left in FRs.
- **Observation:** most findings fall under the v1.3.0 traceability rules removed in v2.0.0.

### Run 7

- **Invalid:** the generating session had seen the run 6 review.

### Run 8

- **Inputs:** constitution v2.2.0 and EARS-aligned template, both committed (`cbddfd6`).
- **Validity:** valid. Generated by a fresh sub-agent (agent-run) with only the `/speckit-specify` command and the fixed input.
- **Branch name:** `001-add-task-with-title` (the generator picks the short name); compare with `git diff pilot/run-07:specs/001-tracer-task-list/spec.md pilot/run-08:specs/001-add-task-with-title/spec.md`.
- **Improved:** Q1, Q2, Q5 dropped to 0 → the v2.2.0 traceability rules work. First use of the Complex pattern (FR-008).
- **Remaining (Q 9):**
  - Vague terms (3): "valid title" defined only by negation; "later/returns"; undefined failure conditions.
  - Overlapping FRs (2): FR-008 and FR-005 restate FR-002.
  - Unmeasurable success criteria (2): "95% of first-time users"; "under 10 seconds" with no method.
  - Behavior only in Assumptions (1): no title length limit.
  - Template leftover (1): `*(include if feature involves data)*`.
- **Scorer variance:** run 5–7 scorers did not count the "under 10 seconds" criterion; run 8's did. Normalized total: 8.
- **Exit criteria:** EARS Q = 1 → passes; run 1 of 3 in a row.

### Run 9

- **Inputs:** same as run 8 (`cbddfd6`). Agent-run. Branch `001-add-task-title`.
- **EARS signals:** 0. Every FR traced, every edge case covered, all failure modes (invalid input, over-length, failed save, failed load) as If … then.
- **Remaining (Q 3):** vague terms only: "valid title", "spaces" vs "whitespace", undefined duplicate-match rule.
- **Exit criteria:** passes; run 2 of 3 in a row.

### Run 10

- **Inputs:** same as run 8 (`cbddfd6`). Agent-run. Branch `001-add-task-title`.
- **EARS signals:** 0. Uses While, When, Ubiquitous, Complex (FR-004), and If … then correctly.
- **Remaining (Q 2):** "valid title" undefined in FR-002; unmeasurable SC-005 (95% of first-time users).
- **Exit criteria:** passes; run 3 of 3 in a row → reliability criterion met.

### Runs 8–10 summary

- **Reliable:** met. EARS signals 1, 0, 0 on three valid runs in a row on unchanged inputs.
- **Simple:** met. Principle II has 6 rules.
- **Variance in product decisions, not in EARS form:** the title limit varied (none in run 8, 200 in runs 9–10); branch short names varied.
- **Recurring general signal:** "valid title" undefined (runs 8–10); unmeasurable user-study success criterion (runs 8, 10).
- **Caveat:** all three runs were agent-run; no manual top-level session run under v2.2.0.

### Run 11

- **Inputs:** same constitution and template (`cbddfd6`). Second domain: "Tracer feature: a user can book a meeting room for a time slot and see their bookings. Reject overlapping bookings."
- **Generator and scorer:** Sonnet sub-agents (runs 8–10: Opus). Branch `001-room-booking`.
- **Valid:** yes.
- **Fails II-2:** FR-009 ("**While** two overlapping requests for the same room are processed at the same time, System MUST save exactly one and reject the other") writes an unwanted event (a concurrent conflict) as a state. EARS: unwanted behavior → **If** … **then**.
- **Generator self-check missed it:** checklist 16/16 and "all FRs in EARS form".
- **EARS signals (1):** "no minimum slot granularity" only in Assumptions.
- **General (5):** vague "valid booking" and "same time"; FR-004 and FR-009 overlap FR-002; unmeasurable SC-005.
- **Worked in the new domain:** traceability (Q1, Q2 = 0); all failure modes covered; Complex used correctly (FR-011); P2 story added and kept out of the tracer.
- **Confounded:** domain and model changed together; the cause of the II-2 miss is not isolated.
- **Exit criteria (optional second input):** not met.

### Run 12 (experiment: no EARS principle)

- **Question:** does the template alone (EARS examples) produce compliant specs without Principle II?
- **Inputs:** constitution v2.2.0 with Principle II removed (`813c454`, kept only in the tag); template unchanged; same input and model as run 11.
- **Scored against v2.2.0** (with Principle II) for comparability.
- **Result vs run 11:** constitution checks 2/4 (run 11: 3/4); EARS signals 8 (run 11: 1); total 15 (run 11: 6).
- **Template alone kept the sentence form:** When, If … then, While, Complex, Ubiquitous, bold keywords.
- **Lost without Principle II:** traceability (3 FRs with no scenario, 1 edge case with no FR); failed-save and failed-load FRs; behavior moved into Assumptions (2).
- **Same miss as run 11:** the concurrent conflict written as While (FR-011). The miss does not depend on Principle II wording; likely the model or the template's While example.
- **Scorer variance:** II-1 failed for a definitional FR (FR-004) nearly identical to run 11 FR-003, which passed.
- **Confounds:** the template comment still pointed to "Constitution II" (the generator noticed and removed it); the version line still read v2.2.0.
- **Conclusion:** the template carries EARS form; Principle II carries traceability and failure-mode coverage. Both are needed.

### Run 13

- **Inputs:** constitution v2.2.0; template with an If … then conflict example (`bfb6b24`); same input and model as runs 11–12.
- **Fixed:** the concurrent conflict is now If … then (FR-010); constitution checks 4/4.
- **Over-corrected:** If … then used for normal acceptance (FR-004 back-to-back slot, FR-005 other room) → Q3 = 2. Principle II says errors MUST use If … then, but not that If … then is only for errors (v1.2.0 had "only").
- **EARS signals (4):** Q3 = 2; two decisions only in Assumptions (no maximum length; minute precision and time zone).
- **General (8):** vague terms (3); overlapping FRs (2); unmeasurable SC-004; template comment and `*(include if …)*` marker left in the spec.
- **Exit criteria (optional second input):** not met (EARS Q 4 > 3).

### Run 14 (experiment: no EARS principle + template fix)

- **Temporary change (runs 12–28):** Principle II removed on the long-lived branch `pilot-exp-no-ears` (`aef2b0e`); made permanent by the v3.0.0 adoption.
- **Inputs:** template with If … then conflict example (`bfb6b24`); same input and model as runs 11–13. Scored against v2.2.0.
- **EARS form correct (4/4):** conflict as If … then (FR-008); no If … then for normal behavior; Ubiquitous, When, Complex used correctly.
- **Still lost without Principle II:** 4 FRs with no scenario (invalid range, past slot, concurrent, unknown room); no failed-save or failed-load FR; 1 decision only in Assumptions. EARS signals 7 (run 12: 8).
- **Comparison:** run 13 (with Principle II, same template) EARS signals 4; run 14 (without) 7.
- **Conclusion:** the template fix carries the If … then pattern without constitution help; traceability and failure-mode coverage still need Principle II.

### Run 15 (experiment: template carries completeness, no EARS principle)

- **Inputs:** constitution without Principle II; template (`ec314d8`, experiment branch only) with: FR comment (clause order, cite scenarios, P1 failure modes), scenario citations in every FR example, one If … then example per failure mode (invalid input, conflict, failed save, failed load), edge cases as "case → FR", "no system behavior in Assumptions".
- **Result:** constitution checks 4/4 (scored against v2.2.0); EARS signals 1; total 9.
- **Completeness without Principle II:** every FR cites a scenario; every edge case names its FR; all four failure modes as If … then; no If overuse.
- **EARS signal (1):** "a user sees only their own bookings" only in Assumptions.
- **General (8):** vague terms (4); FR-005 and FR-007 overlap FR-004; SC-004 not objective; `*(include if …)*` marker.
- **Comparison (Sonnet, booking input):** run 13 (Principle II + earlier template) EARS 4; run 14 (no Principle II, earlier template) EARS 7; run 15 (no Principle II, completeness template) EARS 1.
- **Conclusion:** one run suggests the template alone can carry both EARS form and completeness; reliability not yet shown.
- **Exit criteria (optional second input):** passes for this run.

### Template correction after run 15 (EARS alignment)

- **Issue (owner review against EARS):** the run 15 template listed domain-specific failure lines (invalid input, conflict, save fails, load fails) and non-EARS conventions. EARS defines one unwanted-behavior pattern for "faults, failures or errors".
- **Run 15 is possibly overfit:** the template named the exact failure modes the booking feature needed.
- **New template (`pilot-exp-no-ears`):** one line per EARS pattern, labeled (Ubiquitous, Event-driven, State-driven, Unwanted behavior, Optional feature, Complex); general slots; neutral examples. Scenario citations, case → FR edge cases, and the Assumptions note removed. The If conflict example (`bfb6b24`) is no longer in this template.
- **Rubric Q5 generalized:** "faults, failures, or errors that apply to the P1 path"; runs 5–15 were scored with the earlier wording (invalid input, failed save, failed load).

### Run 16 (experiment: EARS-pure template, no EARS principle)

- **Inputs:** constitution without Principle II; EARS-pure template (`3dc5328`); same input and model as runs 11–15. Scored against v2.2.0 with the generalized Q5.
- **EARS form:** all patterns used except Optional feature; pattern labels copied into the spec ("FR-005 (Unwanted behavior): …"); no If … then for normal behavior.
- **Constitution checks 2/4:** FR-009 "System MUST NOT" (literal II-1 fail); concurrent conflict written as Complex While … when (II-2 fail). Both are project rules, not EARS: EARS allows a negative response and a Complex requirement for a concurrent request.
- **Completeness lost:** 5 FRs with no scenario; no failed-save or failed-load FR; 2 decisions only in Assumptions. EARS signals 9.
- **Conclusion:** EARS itself is form only. The pure template carries the form; traceability, fault coverage, and "errors as If … then" are project rules beyond EARS and need a rule somewhere (runs 12, 14, 16 lose them; runs 8–10, 13, 15 have them).

### Run 17 (experiment: EARS-pure template + Traceable Requirements principle)

- **Inputs:** EARS only in the template (`3dc5328`); constitution Principle II replaced by "Traceable Requirements" with no EARS wording (`34867ad`): FR → scenario, edge case → FR, each P1 fault, failure, or error → FR. "Errors as If … then" dropped.
- **Result:** constitution checks 4/4 (against v2.2.0); EARS signals 2; total 12. Passes the exit threshold.
- **Worked:** full traceability (Q1, Q2 = 0); clean EARS form; errors as If … then without a rule requiring it.
- **Gap:** the general fault rule was read as input errors only; failed save and failed load still missing (Q5 = 2).
- **Not caught by the rubric:** concurrent overlapping requests not covered at all; runs 11–16 covered them.
- **Comparison (Sonnet, booking):** run 16 (same template, no completeness rule) EARS 9 → run 17 EARS 2.

### Runs 18–20 (experiment: EARS-pure template + Traceable Requirements naming fault categories)

- **Inputs:** EARS-pure template (`3dc5328`); Traceable Requirements rule 3 now names "invalid input, failed operations, and conflicting requests" (`8e07fe5`). No EARS in the constitution. Same input and model as runs 11–17.
- **Run 18:** 3/4 (FR-014 puts "when" after "System MUST": clause-order slip); EARS 2. Covered failed save, failed load, and conflict.
- **Run 19:** 4/4; EARS 2. Failed save only as a general "fails for any reason"; failed load missing.
- **Run 20:** 4/4; EARS 3. Failed save covered; failed load missing; midnight-spanning bookings only in Assumptions.
- **Streak:** runs 19–20 pass → 2 of 3.
- **Recurring gap:** failed load (missing in runs 17, 19, 20); the general "failed operations" category is applied to the write path but not the read path.
- **Conflict handling fixed:** concurrent conflicts as If … then in runs 18–20 without a template example.

### Run 21

- **Inputs:** unchanged from runs 18–20.
- **Fails II-2:** concurrent conflict written as Complex (While … when); its While clause is an event, not a state, so it is also an EARS misuse.
- **EARS signals 3:** no failed-save or failed-load FR despite "failed operations" in the rule; past-booking decision only in Assumptions.
- **Streak reset:** runs 19–20 pass, run 21 fails.
- **Setup summary (runs 17–21, Sonnet):** 3 of 5 pass. Recurring misses: concurrent conflict as While (runs 11, 12, 16, 21); failed operations omitted or partial (runs 17, 19, 20, 21).

### Runs 22–24 (experiment: EARS slot definitions in template)

- **Change:** template slots only (`3597a2b`): While = "state that holds, not an event"; If = "fault, failure, or error, e.g. invalid input, a failed read or write, a conflicting request". Constitution unchanged.
- **Run 22:** 4/4; EARS 2. All fault categories covered, incl. failed load.
- **Run 23:** 3/4; EARS 2. FR-014 trailing "when" after System MUST; failed load missing.
- **Run 24:** 3/4; EARS 0. FR-003 trailing "when" after System MUST; all fault categories covered.
- **Fixed:** concurrent conflict as If … then in 3 of 3 runs. Failed read and write covered in 2 of 3.
- **Remaining miss:** clause order on the empty-list FR (runs 18, 23, 24): "While no bookings, System MUST show … when the user views". The state needs a trigger, and the generator appends it after the response instead of using Complex.
- **Streak:** 0 of 3.

### Runs 25–27 (experiment: explicit clause-order rule in template)

- **Change:** template EARS comment only (`5e88652`): "Put every condition before System MUST. If a requirement has both a state and a trigger: use Complex." Constitution unchanged.
- **Run 25:** 4/4; EARS 2 (failed save, failed load).
- **Run 26:** 4/4; EARS 1 (failed load).
- **Run 27:** 4/4; EARS 2 (failed save, failed load).
- **Reliability criterion met:** 3 valid runs in a row, all section A checks passing, EARS signal total ≤ 3 (Sonnet, meeting-room input).
- **Simplicity criterion met:** Principle II (Traceable Requirements) has 3 rules.
- **Clause order:** empty-list FR as plain While in 3 of 3 runs.
- **Conflict:** If … then in 6 of 6 runs since the slot definitions.
- **Known weak spot:** failed read/write. Failed load missing in runs 25–27; failed save missing in 25 and 27. The constitution's third rule names "failed operations", so the generator does not fully follow it.
- **Not yet tested:** this setup on a second input (optional criterion).

### Run 28 (passing setup on a second input)

- **Input:** task-list feature (runs 1–10 input); setup unchanged from runs 25–27.
- **Result:** 4/4; EARS 2; full total 6. Optional criterion met.
- **Signals:** FR-006 uses If … then to accept duplicate titles (Q3); failed load missing (Q5).
- **All exit criteria met:** reliable (runs 25–27), simple (3 rules), second input (run 28).
- **Known weak spots for adoption:** failed load omitted in 4 of 4 runs (25–28); occasional If … then for accepted, non-error cases (runs 13, 28).

## Cross-run findings (runs 5–7)

All three pass the constitution checks (4/4); quality signals stay at 11–13.
Recurring gaps, none covered by constitution v2.1.0:

- **FRs with no acceptance scenario (Q1, 3–4 per run):** trimming, empty-list message, length limit.
- **Edge-case decisions with no FR (Q2, 1–2 per run):** duplicate titles, special characters.
- **No failed-load FR (Q5, every run).**
- **Vague terms (Q6, 2–4 per run):** "later", "valid", "whitespace", "cannot be saved".
- **Unmeasurable user-study success criterion (Q8, every run).**

Q1, Q2, and Q4 match the v1.3.0 rules removed in v2.0.0.
The failed-load gap matches the v1.3.0 rule "If … then FR for each P1 failure mode: invalid input, failed save or load, …".

### Runs 29–30 (verify: "System SHALL" keyword)

- **Change:** template keyword "System MUST" → "System SHALL" (`5711f31`, branch `ears-shall-keyword`), to match FRET's FRETish grammar. Rubric II-1 and the scoring baseline swapped the keyword only.
- **Run 29:** 3/4; EARS 0; full total 4. FR-009 trailing "when" after System SHALL.
- **Run 30:** 3/4; EARS 3; full total 9. FR-011 same slip.
- **Clause-order slip on the empty-list FR:** MUST without the clause-order line 3 of 3 (runs 18, 23, 24); MUST with it 0 of 4 (runs 25–28); SHALL with it 2 of 2 (runs 29–30).
- **Inference:** "shall … when …" is the classic legacy requirement sentence; SHALL appears to pull the generator back to it.
- **Verify paused** after run 30; the 3-in-a-row criterion cannot be met before run 33. `ears-shall-keyword` not merged.

### Runs 31–35 (verify: "System SHALL" + Complex display example)

- **Change:** Complex example replaced with state + trigger + display response: "**While** the library is empty, **when** the user opens the library, System SHALL show an empty-library message" (`896de7e`).
- **Run 31:** 4/4; EARS 2. Pass.
- **Run 32:** 3/4 (II-2: concurrent conflict written as **When**); EARS 2.
- **Run 33:** 4/4; EARS 3. Pass.
- **Run 34:** 4/4; EARS 4 (Assumptions-only ×2; failed load; unknown room / malformed time). Over the limit.
- **Run 35:** 4/4; EARS 4 (Assumptions-only; failed save, failed load, malformed time). Over the limit.
- **Clause order:** correct in 5 of 5 runs; the Complex example fixed the SHALL slip.
- **Section A:** 4 of 5 runs pass.
- **Blocking issue:** completeness, not EARS form. Failed load missing in 5 of 5; failed save in 1 of 5; malformed-input cases in 2 of 5.
- **Streak:** 0 of 3. Verify paused; `ears-shall-keyword` not merged.
- **Scorer variance:** T-1 marked "mixed" in runs 31 and 32 although **when** is bold; corrected in the score sheets.

### Runs 36–38 (verify: constitution v3.0.1, "failed reads and writes")

- **Change:** constitution v3.0.1 (`1d99e89`), PATCH: Principle II third rule "failed operations" → "failed reads and writes".
- **Run 36:** 4/4; EARS 0; total 5. Pass.
- **Run 37:** 4/4; EARS 0; total 7. Pass.
- **Run 38:** 4/4; EARS 1; total 7. Pass.
- **Failed read:** covered in 3 of 3 runs (missing in runs 25–35).
- **Failed write:** covered in 3 of 3 runs.
- **Clause order:** correct in 3 of 3 runs.
- **Streak:** 3 of 3 (runs 36–38). Reliability criterion met with "System SHALL".
- **Rubric gap:** run 36 has no FR for concurrent conflicting requests. v3.0.1 names "conflicting requests"; the v2.2.0 baseline Q5 list does not, so it is not counted.

## Outcome (2026-12-04)

- **Adopted** on `main` (merge `126bffe`): constitution v3.0.0 (`a5e9890`) and the spec template at `5e88652`.
- **Constitution:** Principle II redefined from EARS Requirements to Traceable Requirements (3 rules, no EARS wording). MAJOR bump 2.2.0 → 3.0.0.
- **Template:** EARS-only Functional Requirements block: one labeled example per pattern; While = state that holds, not an event; If = fault, failure, or error; "Put every condition before System MUST. If a requirement has both a state and a trigger: use Complex."
- **Exit criteria:** reliable (runs 25–27), simple (3 rules), second input (run 28).
- **Pilot branches** `pilot-exp-no-ears` and `constitution-v1.1.0` deleted after merge; all runs stay reachable through the `pilot/run-NN` tags.
- **Amended** on `main` (merge of `ears-shall-keyword`): template keyword "System SHALL" (`5711f31`) with a Complex display example (`896de7e`), and constitution v3.0.1 (`1d99e89`). Verified by runs 36–38.

## Open items

- **Resolved:** failed load omitted in runs 25–35; covered in runs 36–38 after v3.0.1.
- **Follow-up (not blocking):** concurrent conflicting requests missing in run 36; the scoring baseline does not count "conflicting requests".
- **Follow-up (not blocking):** If … then used for accepted, non-error cases (runs 13, 28).
- Decide how to adopt: merge `constitution-v1.1.0` into `main`.
