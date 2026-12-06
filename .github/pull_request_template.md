## Summary

<!-- What changes and why. Link the spec, e.g. specs/004-feature-name/spec.md -->

## Proof receipt

<!--
List each requirement this pull request adds or changes, under one of the three headings.
If a heading has no rows: write "None".
If the pull request changes no requirement (e.g. docs, CI): write "No requirement changes" and delete the tables.
-->

### Verified

Proved by Verus in `just verify` (gate 10). Rule IDs: the spec's `data-model.md`.

| Rule | Function | Requirement | Planted bug rejected |
| ---- | -------- | ----------- | -------------------- |
|      |          |             |                      |

<!-- e.g. | PR-5 | `TaskList::can_add` | FR-023 | `us2_02-can-add-admits-101st.patch` | -->

### Tested

Checked by tests on sampled inputs or runs, not proved.

| Requirement | Tests | Gate |
| ----------- | ----- | ---- |
|             |       |      |

<!-- e.g. | FR-018 | `us2_04_stale_if_match_is_412_task_changed_with_the_current_task` | 2 | -->

### Trusted

Assumed, not proved. Each entry is in `proofs/trusted-list.md` with its covering tests.

| Entry | Assumption | Covering tests |
| ----- | ---------- | -------------- |
|       |            |                |

<!-- e.g. | TL-1 | PostgreSQL `FOR UPDATE` lets one status change at a time read and write the task | `random_interleavings_never_lose_an_update` | -->
