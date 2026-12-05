# Contract: `proofs/trusted-list.md`

One list of everything the proofs assume and do not prove (FR-009). Checked by
`scripts/check-trusted-list.sh` in `just lint`, gate 1 (FR-010).

## Format

A title, one short paragraph, then one Markdown table with exactly these columns:

| Column | Content |
|--------|---------|
| ID | `TL-<n>`, never reused |
| Assumption | What is taken as true, in one sentence |
| 001 FR | Requirements it supports, e.g. `FR-018` |
| Why not proved | One of: database behavior, I/O and SQL, HTTP layer, UI, assumed library fact, tool trust |
| Covering tests | One or more test names in backticks, separated by commas |

Initial entries: [data-model.md](../data-model.md#trusted-list).

## Check rules (`scripts/check-trusted-list.sh`)

- Every backticked name in the last column MUST match one test:
  - Rust: `fn <name>` in `crates/*/tests/**/*.rs` or in a `#[cfg(test)]` module under
    `crates/*/src`
  - UI: `test('<name>'` in `ui/e2e/**/*.ts` or `ui/src/**/*.test.ts`
  - Tool trust: a path to an existing script (e.g. `scripts/check-planted-bugs.sh`)
- On a missing name: print `trusted-list: TL-<n> names missing test <name>` and exit 1
- On a malformed table (wrong columns, empty test column): exit 2 with the line number
- The script reads files only; it runs no tests. Each test runs in its own gate.

## Completeness rule (review, not script)

Every part of 001 FR-010, FR-018, and FR-023 is either a proved rule
([data-model.md](../data-model.md#proved-rules)) or a trusted-list entry (spec US3, SC-003).
`/speckit-converge` checks this.
