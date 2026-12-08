# Contract: `proofs/trusted-list.md`, second feature

Base contract: `specs/002-proved-domain/contracts/trusted-list.md`. This file lists only the
changes (research R6).

## Format changes

| Item | 002 | Now |
|------|-----|-----|
| Entries table, 3rd column | `001 FR`, e.g. `FR-018` | `Requirement`, feature number in each value, e.g. `001 FR-018`, `005 FR-002`, `001 R9` |
| Completeness table, 1st column | `001 FR` | `Requirement`, e.g. `001 FR-010`, `005 FR-001` |
| Rule catalogs (`PR-<n>`) | `specs/002-proved-domain/data-model.md` | That file and `specs/005-verus-pilot/data-model.md` |

The 13 existing rows keep their content; only the requirement values gain the `001 ` prefix.
Allowed reasons, ID rules, and covering-test rules stay as in 002.

## Check rules (`ui/tests/repo/trusted-list.test.ts`)

- `us3_01_each_entry_states_assumption_reason_and_tests`: unchanged
- `us3_02_every_named_test_exists`: unchanged
- `us3_03_every_rule_part_is_proved_or_listed`: the completeness table has at least one row
  for each of `001 FR-010`, `001 FR-018`, `001 FR-023`, `005 FR-001`, `005 FR-002`; every
  `PR-<n>` named exists in one of the two rule catalogs; every `TL-<n>` named exists in the
  entries table

New entries and completeness rows: [data-model.md](../data-model.md#trusted-list-entries).
