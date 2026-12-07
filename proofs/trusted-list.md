# Trusted list

Everything the proofs assume and do not prove. Each entry names why it is not proved and the tests
that cover it. `ui/tests/repo/trusted-list.test.ts` checks that every named test exists (gate 1).

## Entries

| ID    | Assumption                                                                                                                                                            | Requirement                        | Why not proved       | Covering tests                                                                                                                                    |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| TL-1  | PostgreSQL `FOR UPDATE` on the task row lets one status change at a time read and write the task                                                                      | 001 FR-018                         | Database behavior    | `us2_04_two_concurrent_changes_from_one_version_store_exactly_one`, `random_interleavings_never_lose_an_update`                                   |
| TL-2  | The list row lock and `task_count` order concurrent adds; positions stay unique                                                                                       | 001 FR-010, 001 FR-016, 001 FR-023 | Database behavior    | `us1_18_concurrent_adds_are_each_stored_once`, `us1_22_concurrent_adds_to_a_list_with_99_tasks_add_exactly_one`, `concurrent_adds_near_the_limit` |
| TL-3  | Rows map to domain values without change (version, position, status)                                                                                                  | 001 FR-010, 001 FR-018             | I/O and SQL          | `us2_01_compare_and_set_succeeds_from_the_current_version`, `us2_05_change_and_change_back_then_a_change_from_the_first_version_is_rejected`      |
| TL-4  | Lists are read back in stored order (`ORDER BY position`)                                                                                                             | 001 FR-010                         | I/O and SQL          | `us1_07_tasks_keep_their_order_after_reload`                                                                                                      |
| TL-5  | The API turns `Stale` into `412` with the current task                                                                                                                | 001 FR-018                         | HTTP layer           | `us2_04_stale_if_match_is_412_task_changed_with_the_current_task`                                                                                 |
| TL-6  | The browser shows the current status and the notice                                                                                                                   | 001 FR-018                         | UI                   | `us2_04_second_concurrent_change_is_rejected_with_notice`                                                                                         |
| TL-7  | A full list answers `409`                                                                                                                                             | 001 FR-023                         | HTTP layer           | `us1_21_list_full_at_100_is_409`                                                                                                                  |
| TL-8  | Standard-library facts assumed in `verus-trusted` (e.g. `NonZeroU32::saturating_add`)                                                                                 | 001 FR-018                         | Assumed library fact | `next_version_is_one_more_and_never_wraps`, `positions_run_from_one_to_the_task_limit`                                                            |
| TL-9  | Verus, Z3, and `vstd` check proofs correctly                                                                                                                          | all                                | Tool trust           | `scripts/check-planted-bugs.sh`                                                                                                                   |
| TL-10 | `Task::new` stores the list and position it is given (its body reads `Version::INITIAL`, which has no Verus spec)                                                     | 001 FR-005, 001 FR-010             | Trusted code         | `adds_keep_count_positions_and_limit`                                                                                                             |
| TL-11 | The derived `PartialEq` of `ListId` agrees with spec equality (`verus_specs.rs`)                                                                                      | 001 FR-010                         | Trusted code         | `restore_rejects_a_task_of_another_list`, `restore_rebuilds_a_valid_list`                                                                         |
| TL-12 | `InvalidStoredData::new` returns an error value and does not panic (`external_body`; the proofs read the error as opaque)                                             | 001 FR-010, 001 FR-023             | Trusted code         | `restore_rejects_more_tasks_than_the_limit`, `restore_rejects_positions_that_are_not_one_to_n`                                                    |
| TL-13 | When a list is full, the browser keeps the entered text and shows the notice                                                                                          | 001 FR-023                         | UI                   | `us1_21_list_is_full_at_the_task_limit`                                                                                                           |
| TL-14 | `spa_guard` reads the path as received (not decoded) and replaces an unreadable path with `/`, so the SPA fallback answers                                            | 001 R9, 005 FR-002                 | HTTP layer           | `paths_the_file_system_rejects_fall_back_like_any_unknown_path`                                                                                   |
| TL-15 | `immutable_guard` answers `404` for an unreadable hashed-asset path, never `index.html`                                                                               | 001 R9, 005 FR-002                 | HTTP layer           | `paths_the_file_system_rejects_fall_back_like_any_unknown_path`, `missing_immutable_asset_is_404_not_cached_index`                                |
| TL-16 | The file system rejects a NUL byte, a name over 255 bytes, or a path of 4096 bytes or more, and accepts a 255-byte name; `ServeDir` answers `500` for a rejected path | 004 FR-009, 005 FR-002             | I/O and SQL          | `paths_the_file_system_rejects_fall_back_like_any_unknown_path`, `us3_02_a_255_byte_file_name_is_served`                                          |

## Completeness

Every part of 001 FR-010, FR-018, FR-023 and 005 FR-001, FR-002 is proved (PR-n, see
`specs/002-proved-domain/data-model.md` and `specs/005-verus-pilot/data-model.md`) or listed above
(TL-n).

| Requirement | Part                                                                             | Covered by        |
| ----------- | -------------------------------------------------------------------------------- | ----------------- |
| 001 FR-010  | Each task has a position from 1 to 100                                           | PR-4              |
| 001 FR-010  | A new task takes the next position, earlier tasks keep theirs                    | PR-6, PR-7, TL-10 |
| 001 FR-010  | Stored tasks rebuild with positions 1..n in order                                | PR-8, TL-12       |
| 001 FR-010  | Stored rows map to domain values                                                 | TL-3, TL-11       |
| 001 FR-010  | Tasks read back in stored order, oldest first                                    | TL-4              |
| 001 FR-010  | Concurrent adds keep positions unique                                            | TL-2              |
| 001 FR-018  | A change from a stale version is rejected, the task stays unchanged              | PR-1              |
| 001 FR-018  | Versions start at 1 and never pass the maximum                                   | PR-2, PR-3, TL-8  |
| 001 FR-018  | Two concurrent changes from one version store exactly one                        | TL-1              |
| 001 FR-018  | The API answers `412` with the current task                                      | TL-5              |
| 001 FR-018  | The browser shows the current status and the notice                              | TL-6              |
| 001 FR-018  | Stored version and status map to domain values                                   | TL-3              |
| 001 FR-023  | A list with 100 tasks admits no task                                             | PR-5, PR-6, PR-7  |
| 001 FR-023  | Stored lists never exceed 100 tasks                                              | PR-8, TL-12       |
| 001 FR-023  | Concurrent adds near the limit admit exactly the room left                       | TL-2              |
| 001 FR-023  | The API answers `409`; the UI keeps the entered text and shows the notice        | TL-7, TL-13       |
| 005 FR-001  | A segment decodes left to right, `%` + escape → one byte, else the byte as is    | PR-9              |
| 005 FR-002  | A path of 4096 bytes or more is unreadable                                       | PR-10             |
| 005 FR-002  | A segment decoding to more than 255 bytes or to byte 0 makes the path unreadable | PR-9, PR-10       |
| 005 FR-002  | The middleware turns an unreadable path into the SPA fallback or `404`           | TL-14, TL-15      |
| 005 FR-002  | The file system rejects exactly these paths                                      | TL-16             |
