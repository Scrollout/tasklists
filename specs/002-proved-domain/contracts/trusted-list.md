# Contract: `proofs/trusted-list.md`

One list of everything the proofs assume and do not prove (FR-009). Checked by
`ui/tests/repo/trusted-list.test.ts` (Vitest), run by `just repo-checks` inside `just lint`, gate 1
(FR-010). Gate 1 runs on every change, documentation-only changes included.

## Format

A title, one short paragraph, the entries table, then the completeness table.

**Entries table**: exactly these columns (data-model.md `Trusted-list entry` fields):

| Column | Content |
|--------|---------|
| ID | `TL-<n>`, never reused |
| Assumption | What is taken as true, in one sentence |
| 001 FR | Requirements it supports, e.g. `FR-018` |
| Why not proved | One of: database behavior, I/O and SQL, HTTP layer, UI, assumed library fact, trusted code (own code the proofs take on trust: `external_body` or derived), tool trust |
| Covering tests | One or more test names in backticks, separated by commas |

**Completeness table**: columns `001 FR`, `Part`, `Covered by`; `Covered by` names one or more
`PR-<n>` (proved rule) or `TL-<n>` (entry) IDs.

Initial entries: [data-model.md](../data-model.md#trusted-list).

## Check rules

Tests in `ui/tests/repo/trusted-list.test.ts`, named after spec US3 scenarios:

- `us3_01_each_entry_states_assumption_reason_and_tests`: every entry row has all 5 columns
  filled, an ID of the form `TL-<n>`, and a reason from the allowed list
- `us3_02_every_named_test_exists`: every backticked name in `Covering tests` matches one test:
  - Rust: `fn <name>` in `crates/*/tests/**/*.rs` or in a `#[cfg(test)]` module under
    `crates/*/src`
  - UI: `test('<name>'` in `ui/e2e/**/*.ts` or `ui/tests/**/*.test.ts`
  - Tool trust: a path to an existing script (e.g. `scripts/check-planted-bugs.sh`)
  - On a missing name, the failure message is `TL-<n> names missing test <name>`
- `us3_03_every_rule_part_is_proved_or_listed`: the completeness table lists 001 FR-010,
  FR-018, and FR-023, each with at least one row, and every `PR-<n>` or `TL-<n>` it names exists
  (`PR-<n>` in [data-model.md](../data-model.md#proved-rules), `TL-<n>` in the entries table)

The tests read files only; they run no other tests. Each named test runs in its own gate.
