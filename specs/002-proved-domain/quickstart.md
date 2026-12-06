# Quickstart: Proved Domain Rules

Validation guide for feature 002. Commands run from the repository root, with
`export PATH="$HOME/.cargo/bin:$PATH"`. Contracts: [just-verify](contracts/just-verify.md),
[trusted list](contracts/trusted-list.md). Rules and planted bugs:
[data-model.md](data-model.md).

## 1. Prerequisites

- `rustup`, `just`, Docker (for gates 5–9), as for feature 001
- Network access once, for `just verus-tools` (Verus release zip and Rust toolchain)

## 2. Proof check (US1, US2)

```sh
just verify
```

Expected:

- `verify-proofs` → `verification results:: N verified, 0 errors` (N = 41 at the time of writing)
- `verify-planted` → one `rejected` line per patch in `proofs/planted/` (12 at first), exit 0
- Warm run ≤ 2 minutes (SC-005; about 55 s measured)

## 3. A planted bug is caught (US1 #2, US2 #4)

```sh
git apply proofs/planted/us1_02-change-status-accepts-stale.patch
just verify-proofs      # expected: "error: postcondition not satisfied" at the first `ensures` clause of `Task::change_status` (task.rs), "40 verified, 1 errors"
git apply -R proofs/planted/us1_02-change-status-accepts-stale.patch
```

## 4. A weakened proof or a stale planted bug is caught (US1 #7, FR-017, FR-019)

`just repo-checks` tests both failure lines offline (`us1_07_*`). Against the real proofs, edit
the first `ensures` clause of `Task::change_status` (`expected ≠ version ==> ...`) to `true`, then:

```sh
just verify-planted     # expected: "planted us1_02-...: ACCEPTED — the proof of PR-1 (Task::change_status) no longer rejects this bug", exit 1
git checkout -- crates/domain/src/task.rs
```

## 5. Real status changes use the proved decision (US1 #3–6, FR-006)

```sh
just test         # gates 2–3: domain, features, api tests incl. us2_04 and us2_05
just test-repo    # gate 5: status_cas.rs (two concurrent changes store exactly one)
just build && just e2e   # gate 8: us2_04_second_concurrent_change_is_rejected_with_notice
just perf         # gate 9: p95 ≤ 25 ms with the extra lock read
```

Expected: all pass unchanged from feature 001 (SC-004).

## 6. Trusted list (US3)

```sh
just repo-checks   # Vitest, ui/tests/repo/; also part of just lint
```

Expected: all pass. Rename one test named in `proofs/trusted-list.md` →
`us3_02_every_named_test_exists` fails with `TL-<n> names missing test <name>`.

## 7. Shipped build has no proof code; tool failures fail gate 10 (US1 #9, #10)

```sh
just lint         # clippy -D warnings with forbid(unsafe_code); no cap-lints; runs repo-checks:
                  #   us1_09 (no vstd or verus-trusted in the api build), us1_10_* (offline)
just image-check  # gate 6: size, Trivy, structure test unchanged
```

## 8. Path filter (US4, FR-012, FR-015, FR-018)

On a pull request:

| Change | Gate 4 (TLC) | Gate 10 (proofs) |
|--------|--------------|------------------|
| Only `*.md` under `docs/` | skipped | skipped |
| `crates/domain/src/task.rs` | skipped | runs |
| `specs/001-tasklists-tracer/formal/Tasklists.tla` | runs | skipped |
| `justfile` or `.github/**` | runs | runs |

`just repo-checks` asserts each row (`ui/tests/repo/ci-paths.test.ts` runs `scripts/ci-decide.sh`);
the `changes` job prints the reason for each decision on the pull request. Pushes to main run
every gate.

## 9. Scenario → automated check

Every acceptance scenario of [spec.md](spec.md) and the check that fails when it breaks. Proofs run
in `just verify-proofs`; a planted bug is a patch in `proofs/planted/` that `just verify-planted`
must see rejected; `ui/tests/repo/` tests run in `just repo-checks`. Rule IDs: data-model.md.

| Scenario | Check |
|----------|-------|
| US1 #1 | `us1_01_ci_runs_the_same_just_verify_command` (`ci-paths.test.ts`); `just verify-proofs` (all PR-n proofs, 0 errors) |
| US1 #2 | Proof PR-1 (`Task::change_status`); planted bug `us1_02-change-status-accepts-stale.patch` |
| US1 #3 | Proof PR-1; inherited `us2_04_stale_version_is_rejected_with_the_current_task` (`set_task_status.rs`), `us2_04_stale_if_match_is_412_task_changed_with_the_current_task` (`status_http.rs`) |
| US1 #4 | Proof PR-1; planted bug `us1_04-change-status-skips-version.patch` |
| US1 #5 | Proof PR-1 and PR-2; planted bugs `us1_05-change-status-ignores-max.patch`, `us1_05-version-next-max-inclusive.patch` |
| US1 #6 | Inherited `us2_04_two_concurrent_changes_from_one_version_store_exactly_one` (`status_cas.rs`), `us2_04_second_concurrent_change_is_rejected_with_notice` (`ui/e2e/us2.spec.ts`) |
| US1 #7 | `us1_07_*` in `planted-runner.test.ts` (accepted bug, patch that does not apply, rejected bug, one function's error, colored output) |
| US1 #8 | `us1_08_*` in `ci-paths.test.ts` (docs-only skips gate 10; Rust, `ci`, `justfile`, and main push run it; gate job reads the `proofs` output) |
| US1 #9 | `us1_09_shipped_build_has_no_proof_code` (`shipped-build.test.ts`) |
| US1 #10 | `us1_10_download_failure_fails_the_proof_tool_install`, `us1_10_checksum_mismatch_fails_the_proof_tool_install` (`verus-tools.test.ts`) |
| US2 #1 | Proofs PR-4, PR-6; planted bugs `us2_01-position-new-accepts-zero.patch`, `us2_01-next-position-skips-position.patch` |
| US2 #2 | Proofs PR-5, PR-7; planted bugs `us2_02-can-add-admits-101st.patch`, `us2_02-add-task-appends-when-full.patch`; inherited `us1_21_list_is_full_at_the_limit` |
| US2 #3 | Proof PR-2; planted bug `us2_03-version-next-off-by-two.patch` |
| US2 #4 | Every `us2_*` and `us1_0[245]` patch in `proofs/planted/` (one per rule; `just verify-planted` rejects each) |
| US2 #5 | Proof PR-8; planted bug `us2_05-restore-accepts-101.patch`, `us2_05-restore-accepts-gap.patch`; `restore_rejects_more_tasks_than_the_limit`, `restore_rejects_positions_that_are_not_one_to_n` (`value_objects.rs`) |
| US3 #1 | `us3_01_each_entry_states_assumption_reason_and_tests` (`trusted-list.test.ts`) |
| US3 #2 | `us3_02_every_named_test_exists`; each named test runs in its own gate |
| US3 #3 | `us3_03_every_rule_part_is_proved_or_listed` |
| US4 #1 | `us4_01_rust_only_change_skips_gate_4_and_runs_gate_10`, `us4_03_other_spec_text_and_docs_do_not_run_gate_4` (`ci-paths.test.ts`) |
| US4 #2 | `us4_02_formal_model_change_runs_gate_4` |
| US4 #3 | `us4_04_ci_or_justfile_change_and_push_to_main_run_gate_4` |

`us4_05_*` and `workflow-invariants.test.ts` guard the workflow wiring behind US1 #8 and US4 #1–3.
