# Data Model: Proved Domain Rules

Feature: [spec.md](spec.md) · Plan: [plan.md](plan.md)

No database schema change. No API change. The domain types of feature 001 stay as they are;
this feature attaches proof statements to them and moves one decision into domain code.

## Proved rules

Each rule is a Verus `ensures` (and `requires` where stated) on one function in
`crates/domain`. Spec constants come from `domain::verus_specs` (research R5):
`SPEC_MAX_TASKS = 100`, `SPEC_MAX_VERSION = 2_147_483_647`.

| ID | Function | Statement (plain words) | Spec FR | 001 FR | Planted bugs |
|----|----------|-------------------------|---------|--------|--------------|
| PR-1 | `Task::change_status` | If `expected ≠ version`: `Err`, task unchanged. Else if `version < SPEC_MAX_VERSION`: `Ok`, status = requested, version = old + 1, `updated_at = now`, other fields unchanged. Else: `Err`, task unchanged | FR-001, FR-002, FR-003 | FR-017, FR-018, FR-020 | accepts-stale, skips-version, ignores-max |
| PR-2 | `Version::next` | `v < SPEC_MAX_VERSION` → `Some(v + 1)`; else `None` | FR-002, FR-003 | FR-018 | off-by-two, max-inclusive |
| PR-3 | `Version::new` | `Ok` exactly for `1..=SPEC_MAX_VERSION`, with that value | FR-003 | FR-018 | accepts-zero |
| PR-4 | `Position::new` | `Some(p)` with `p = n` exactly for `1..=SPEC_MAX_TASKS`; else `None` | FR-004 | FR-010 | accepts-zero |
| PR-5 | `TaskList::can_add` | `result == (count < SPEC_MAX_TASKS)` | FR-005 | FR-023 | admits-101st |
| PR-6 | `TaskList::next_position` | `count < SPEC_MAX_TASKS` → `Ok(p)`, `p = count + 1`; else `Err(ListFull)` | FR-004, FR-005 | FR-010, FR-023 | skips-position |
| PR-7 | `TaskList::add_task` | Room: one task appended at position `len + 1`, earlier tasks unchanged. Full: `Err(ListFull)`, list unchanged | FR-004, FR-005 | FR-010, FR-023 | appends-when-full |
| PR-8 | `TaskList::restore` | `Ok` only if at most `SPEC_MAX_TASKS` tasks, all of this list, with positions `1..=n` in order; else `Err` | FR-004, FR-005 | FR-010, FR-023 | accepts-gap, accepts-101 |

Total: 8 rules, 12 planted bugs (FR-008 requires at least one per rule; SC-002 requires at
least 5).

## Decision flow of a real status change (FR-006)

```text
API  PUT …/status (If-Match: n)
 └─ features::set_task_status          maps outcomes, no decision
     └─ repository (one transaction)
         ├─ idempotency claim
         ├─ lock_task_for_status.sql   SELECT … FOR UPDATE          (trusted: TL-1)
         ├─ Task::change_status(n)     proved decision              (PR-1, PR-2)
         │   ├─ Err  → rollback → Stale(task as read) → 412 task-changed
         │   └─ Ok   → update_task_status.sql (no version predicate)
         └─ idempotency complete, commit → 200
```

## Trusted list

Initial entries for `proofs/trusted-list.md` (format: [contracts/trusted-list.md](contracts/trusted-list.md)).

| ID | Assumption | 001 FR | Why not proved | Covering tests |
|----|------------|--------|----------------|----------------|
| TL-1 | PostgreSQL `FOR UPDATE` on the task row lets one status change at a time read and write the task | FR-018 | Database behavior | `us2_04_two_concurrent_changes_from_one_version_store_exactly_one`, `random_interleavings_never_lose_an_update` |
| TL-2 | The list row lock and `task_count` order concurrent adds; positions stay unique | FR-010, FR-016, FR-023 | Database behavior | `us1_18_concurrent_adds_are_each_stored_once`, `us1_22_concurrent_adds_to_a_list_with_99_tasks_add_exactly_one`, `concurrent_adds_near_the_limit` |
| TL-3 | Rows map to domain values without change (version, position, status) | FR-010, FR-018 | I/O and SQL | `us2_01_compare_and_set_succeeds_from_the_current_version`, `us2_05_change_and_change_back_then_a_change_from_the_first_version_is_rejected` |
| TL-4 | Lists are read back in stored order (`ORDER BY position`) | FR-010 | I/O and SQL | `us1_07_tasks_keep_their_order_after_reload` |
| TL-5 | The API turns `Stale` into `412` with the current task | FR-018 | HTTP layer | `us2_04_stale_if_match_is_412_task_changed_with_the_current_task` |
| TL-6 | The browser shows the current status and the notice | FR-018 | UI | `us2_04_second_concurrent_change_is_rejected_with_notice` |
| TL-7 | A full list answers `409` | FR-023 | HTTP layer | `us1_21_list_full_at_100_is_409` |
| TL-8 | Standard-library facts assumed in `verus-trusted` (e.g. `NonZeroU32::saturating_add`) | FR-018 | Assumed library fact | `next_version_is_one_more_and_never_wraps`, `positions_run_from_one_to_the_task_limit` |
| TL-9 | Verus, Z3, and `vstd` check proofs correctly | all | Tool trust | planted bugs re-checked in gate 10 (`scripts/check-planted-bugs.sh`) |
| TL-10 | `Task::new` stores the list and position it is given (its body reads `Version::INITIAL`, which has no Verus spec) | FR-005, FR-010 | Trusted code | `adds_keep_count_positions_and_limit` |
| TL-11 | The derived `PartialEq` of `ListId` agrees with spec equality (`verus_specs.rs`) | FR-010 | Trusted code | `restore_rejects_a_task_of_another_list`, `restore_rebuilds_a_valid_list` |
| TL-12 | `InvalidStoredData::new` returns an error value and does not panic (`external_body`; the proofs read the error as opaque) | FR-010, FR-023 | Trusted code | `restore_rejects_more_tasks_than_the_limit`, `restore_rejects_positions_that_are_not_one_to_n` |
| TL-13 | When a list is full, the browser keeps the entered text and shows the notice | FR-023 | UI | `us1_21_list_is_full_at_the_task_limit` |

## Entities

- **Proved rule**: ID, function, statement, spec FR, 001 FR, planted bugs. Lives in the code as
  the `verus_spec` attribute; the catalog above is the plan's index of it.
- **Planted bug**: a patch in `proofs/planted/`; targets one rule; the proof check MUST reject
  it (FR-008, FR-017).
  - `name`: `<scenario>-<rule>-<bug>.patch`, e.g. `us1_02-change-status-accepts-stale.patch`;
    `<scenario>` is the spec scenario it tests (constitution III)
- **Trusted-list entry**: one row of `proofs/trusted-list.md`.
  - `ID`: `TL-<n>`, never reused
  - `Assumption`, `001 FR`, `Why not proved`: required; reason from the allowed list in
    [contracts/trusted-list.md](contracts/trusted-list.md#format)
  - `Covering tests`: one or more test names; every name MUST exist (FR-010), checked by
    `us3_02_every_named_test_exists` in `ui/tests/repo/trusted-list.test.ts`
- **Gate 10**: `just verify` = proof check + planted-bug re-check; runs through the `proofs`
  path filter (FR-012, FR-018).
