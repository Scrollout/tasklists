---

description: "Task list for feature 002-proved-domain"
---

# Tasks: Proved Domain Rules

**Input**: Design documents from `/specs/002-proved-domain/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Required. Constitution III: each acceptance scenario maps to an automated check
named after it (map: T037). For each proved rule, the statement comes first and MUST fail
verification against a stub body before the real body (XI). Each planted bug is a standing test
of its rule. Repository-level checks are Vitest tests in `ui/tests/repo/`, written first and
failing first. Repository changes run under the existing 001 tests, which stay green before and
after.

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US4)

## Path Conventions

Rust workspace at the repository root (`crates/*`), scripts in `scripts/`, repository-level
checks in `ui/tests/repo/` (Vitest, node environment, run by `just repo-checks` in `just lint`),
CI in `.github/`, proof artifacts in `proofs/`
([plan.md](plan.md#source-code-repository-root)). Start each shell with
`export PATH="$HOME/.cargo/bin:$PATH"`. Port from the trial worktree
`.claude/worktrees/agent-a4664bf95b616a1dc` where a task says so; do not copy its literals
(research R5).

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Repository checks and Verus tooling that run green with zero proved rules

- [x] T001 Add `ui/vitest.repo.config.ts` (environment `node`, include `tests/repo/**/*.test.ts`), exclude `tests/repo/**` from `ui/vitest.config.ts`, and add recipe `repo-checks` (`cd ui && npx vitest run --config vitest.repo.config.ts --passWithNoTests`) to `justfile`, called from `lint`; add `vitest.repo.config.ts` to `ui/tsconfig.json` `include` next to `vitest.config.ts` (type-checked ESLint needs every `.ts` file in a project); if Knip flags the new config, add it to `ui/knip.jsonc`; `just lint` passes (constitution Tooling parity: one `just lint`)
  Notes: `ui/knip.jsonc` gained `entry: ["vitest.repo.config.ts"]` (Knip flagged the new config). `ui/tsconfig.json` was reflowed by Prettier. `just repo-checks` runs inside `just lint`.
- [x] T002 [P] Port `crates/verus-trusted/` from the trial (its `Cargo.toml` with `[lints] workspace = true`, `src/lib.rs` with the `NonZeroU32::saturating_add` assumption), put `#![forbid(unsafe_code)]` at the top of `crates/verus-trusted/src/lib.rs` (constitution Standards), and add the crate as a workspace member plus `unexpected_cfgs` `check-cfg = ["cfg(verus_only)"]` in `Cargo.toml` (research R1, R2)
- [x] T003 Write `ui/tests/repo/verus-tools.test.ts` first, offline: `us1_10_download_failure_fails_the_proof_tool_install` (runs `scripts/verus-tools.sh` with `VERUS_URL` pointing at an unreachable local port) and `us1_10_checksum_mismatch_fails_the_proof_tool_install` (a fake zip in a temporary `VERUS_CACHE_DIR`); both expect a non-zero exit and a message naming the cause; confirm they fail (script missing) (spec US1 #10, FR-014)
  Notes (red): both tests failed with `scripts/verus-tools.sh: No such file or directory`; green after T004 (2 passed).
- [x] T004 Add pins `verus_version` (`0.2026.11.29.f823b28`), `verus_zip_sha256` (compute from the release asset), `verus_rust_toolchain` (`1.100.0`), and `verus_target_dir` (`target/verus`, the one definition used by every Verus recipe and script) to `justfile`; write `scripts/verus-tools.sh` (download into `VERUS_CACHE_DIR`, default `.cache/verus/<version>/`, skip the download if the zip is present, check the SHA-256 of the cached zip on every run, `rustup toolchain install <pin> --profile minimal`; `VERUS_URL` defaults to the release asset) and recipe `verus-tools` calling it with the pins, following the `tla-tools` pattern per [contracts/just-verify.md](contracts/just-verify.md#recipes); the `us1_10_*` tests pass; ShellCheck-clean (research R7, FR-014)
  Notes: SHA-256 `1cb9ec46bb68674a46697f1abb50b2471eda7bd91604cc5fca616821678acb16` (computed from the downloaded release zip; equals the trial's zip). The script skips `rustup` when the toolchain is installed (offline reruns). Added `verus_cache_dir` (default `.cache/verus/<version>`) to the justfile.
- [x] T005 [P] Write `ui/tests/repo/shipped-build.test.ts`: `us1_09_shipped_build_has_no_proof_code` runs `cargo tree -e normal -p api` and fails if it lists `vstd` or `verus-trusted`; red-check it by making `vstd` a non-optional dependency of `domain` for one run, then revert (spec US1 #9, FR-011)
  Notes (red): with `vstd` non-optional in `domain`, `us1_09` failed (`expected [...] to not include 'vstd'`); reverted, green.
- [x] T006 [P] Extend `scripts/check-layers.sh`: only `domain` may depend on `vstd` or `verus-trusted`, and only as optional dependencies; red-check it by making `verus-trusted` a dependency of `features` for one run, confirm the script fails and names the crate, then revert; run `just shellcheck` (plan: Principle IV)
  Notes (red): with `verus-trusted` as a dependency of `features`, the script exited 1 with `features must not depend on verus-trusted`; reverted. The rule reads `cargo metadata` (optional flag), because `cargo tree -e normal` hides optional dependencies.
- [x] T007 Add optional `vstd` (`=0.0.0-2026-11-29-0413`) and `verus-trusted`, feature `verus`, and `[package.metadata.verus] verify = true` to `crates/domain/Cargo.toml`; add the `cfg(verus_only)` imports to `crates/domain/src/lib.rs`; create `crates/domain/src/verus_specs.rs` (compiled only under `cfg(verus_only)`) with `SPEC_MAX_TASKS = 100` (`// 001 FR-023`) and `SPEC_MAX_VERSION = 2_147_483_647` (`// 001 T157`); `us1_09` still passes (research R1, R5)
- [x] T008 Add recipe `verify-proofs` to `justfile` (`RUSTFLAGS=--cap-lints=warn`, `CARGO_TARGET_DIR={{verus_target_dir}}`, `cargo verus focus -F verus -p domain`); confirm `just verify-proofs` reports 0 errors with no rules yet, and that `just lint` (incl. `cargo deny check` for the `vstd` licenses) and `just test` pass unchanged (research R2, FR-011)
  Notes: `just verify-proofs` reports `2 verified, 0 errors` with no rules; `just lint` and `just test` pass.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Planted-bug runner, tested CI decisions, and gate 10 in CI, used by every story

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T009 Write `ui/tests/repo/planted-runner.test.ts` first, offline (no Verus): `us1_07_accepted_planted_bug_fails_gate_10` runs `scripts/check-planted-bugs.sh` with `PLANTED_DIR` set to a temporary folder holding one patch that applies and `PROOF_CMD` set to a stub that exits 0, and expects exit non-zero and an `ACCEPTED` line naming the patch and its rule; `us1_07_patch_that_does_not_apply_fails_gate_10` uses a patch that does not apply and expects exit non-zero and a `does not apply` line naming it; both check that the temporary worktree is removed; confirm they fail (script missing) (spec US1 #7, FR-017, FR-019)
  Notes (red): 3 tests failed with `scripts/check-planted-bugs.sh: No such file or directory`. A third test, `us1_07_rejected_planted_bug_passes_gate_10`, covers the exit-0 path.
- [x] T010 Write `scripts/check-planted-bugs.sh`: temporary `git worktree` under `target/planted/`; for each patch in `PLANTED_DIR` (default `proofs/planted/`), `git apply` it, read the rule's function from the patch header ([contracts/just-verify.md](contracts/just-verify.md#planted-bug-files)), and run `PROOF_CMD` with the function name (e.g. `Task::change_status`) as its first argument (default: the proof check with `CARGO_TARGET_DIR` from the `verus_target_dir` pin) on that function only, using Verus's `--verify-function` if `cargo verus` passes it through; if it does not, run the patches in parallel worktrees instead and record the choice in research R6; print one line per patch, fail on an accepted or non-applying patch, remove the worktree on exit; add recipes `verify-planted` and `verify` to `justfile`; the `us1_07_*` tests pass; ShellCheck-clean (research R6; [contracts/just-verify.md](contracts/just-verify.md#output); FR-008, FR-017, FR-019)
  Notes: `--verify-function` is passed through by `cargo verus` but needs `--verify-only-module <module>` (taken from the patched file) and saves no time: `cargo verus focus` re-checks `vstd` on every call (about 20 s). The runner uses parallel worktrees, one build directory per job (research R6). A rejection counts only if Verus prints `N errors` with N > 0; any other outcome fails the gate (`the proof check did not run`).
- [x] T011 Write `ui/tests/repo/ci-paths.test.ts` first. Filter step: read `.github/ci-paths.yml` with `yaml` and match sample paths exactly as `dorny/paths-filter` does at the pinned commit `ceb8a2b` (v4.0.3): `picomatch` with options `{ dot: true }`, and with `predicate-quantifier: every` a filter matches a file only if every list item matches; add `picomatch` `2.3.1` and `@types/picomatch` `2.3.3` (the action's versions) as `ui` devDependencies (`just trivy-ui` checks the licenses). Decision step: run `scripts/ci-decide.sh` with the filter results and assert its per-gate outputs; parse `.github/workflows/ci.yml` and assert each path-filtered gate job's `if:` reads its output. Tests: `us1_01_ci_runs_the_same_just_verify_command` (job `verify` runs `just verify`), `us1_08_docs_only_change_skips_gate_10`, `us1_08_rust_change_runs_gate_10`, `us4_01_code_only_change_skips_the_model_check`, `us4_02_model_change_runs_the_model_check`, `us4_03_ci_or_justfile_change_runs_every_gate`; confirm they fail (research R8, R9; FR-012, FR-013, FR-015, FR-016, FR-018)
  Notes: tests `us1_01`, `us1_08_*` (4) and 2 structure checks written first (6 failed before `scripts/ci-decide.sh`, the `proofs` filter, and the `verify` job existed). The `us4_*` tests are deferred to T032 (Phase 6): written now they would keep `just repo-checks` (inside `just lint`) red until then. `picomatch` is pinned to `2.3.2`, not `2.3.1`: Trivy reports CVE-2026-33671 (HIGH) for 2.3.1, fixed in 2.3.2, and `just trivy-ui` is a lint gate. Globs match the same.
- [x] T012 Move the `Decide` logic of the `changes` job in `.github/workflows/ci.yml` into `scripts/ci-decide.sh`: inputs `EVENT`, `CI_CHANGED`, `CODE_CHANGED`, `PROOFS_CHANGED`; outputs `heavy`, `proofs`, and `reason` as `key=value` lines on stdout and to `$GITHUB_OUTPUT` when set; `proofs` is true on a push to main, on the `ci` filter, or on the `proofs` filter. Add filter `proofs` to `.github/ci-paths.yml` as one brace pattern, `"{crates/**/*.rs,**/Cargo.toml,Cargo.lock,rust-toolchain.toml,proofs/**}"` (separate patterns would all have to match); the `Decide` step calls the script and the job outputs `proofs`; the `us1_08_*` tests pass; ShellCheck-clean (research R8, FR-012, FR-018)
  Notes: reason texts now name gates 2-10. `just actionlint`, `just zizmor`, `just shellcheck` pass.
- [x] T013 Add job `verify` "Gate 10 · Code proofs and planted bugs (just verify)" to `.github/workflows/ci.yml`: `needs: changes`, runs on `needs.changes.outputs.proofs == 'true'`, runs `just verify` (the same command as a local run), caches `.cache/verus`, the pinned toolchain, and the `verus_target_dir` (key: `Cargo.lock`, Verus pin, Rust pin), timeout 15 minutes, log to `target/ci/gate-10.log`; add `verify` to `ci-ok` `needs` and its skip rule; add the gate to `scripts/ci-summary.sh`; `us1_01` passes; run `just actionlint` and `just zizmor` (research R8, FR-012, FR-013, FR-014)

**Checkpoint**: `just verify` passes locally with zero rules; gate 10 exists in CI; CI decisions
are tested

---

## Phase 3: User Story 1 - A stale status change is proved to be rejected (Priority: P1) 🎯 MVP

**Goal**: The stale-change decision is proved and is the one real status changes use

**Independent Test**: `just verify` passes; the planted stale-change bug is rejected; the 001
stale-change tests (`us2_04_*`, `us2_05_*`, `random_interleavings_never_lose_an_update`) and
the E2E notice test pass ([quickstart.md](quickstart.md) §2, §3, §5)

### Statements first (red) for User Story 1

- [x] T014 [US1] Write the PR-2 and PR-3 statements ([data-model.md](data-model.md#proved-rules) PR-2 `Version::next`, PR-3 `Version::new`) on `crates/domain/src/task.rs`, using `SPEC_MAX_VERSION`, the first line of each `ensures` clause ending in a `// FR-xxx` comment, wrapped so that line stays within 100 columns (FR-007; `just lint` line-length check); with stub bodies (`None`, `Err`), confirm `just verify-proofs` fails with "postcondition not satisfied"; record the output in the task notes
  Notes (red, stubs `None` and `Err(InvalidVersion)`): `error: postcondition not satisfied` at `task.rs:78` (`Version::new`, `// FR-003`) and `task.rs:102` (`Version::next`, `// FR-002`); `11 verified, 2 errors`. `impl Version` carries `verus_verify` (attribute style needs it for functions without `self`); `Version::INITIAL` is `verus_verify(external)`. Exec calls use `.0.get()`: `Version::get` has no `returns` (private field), so its exec result is unconstrained.
- [x] T015 [US1] Add the type specs `Task` needs (`TaskId`, `ListId`, `Timestamp`, `TaskTitle`, `Position`, `TaskStatus`, `StaleVersion`) to `crates/domain/src/verus_specs.rs` (research R1). List every spec over a third-party crate (`uuid`, `time`, `unicode-segmentation`) in the task notes and keep it opaque (no assumed behavior); if a proof needs an assumed behavior (e.g. `Timestamp` copy or equality), add a TL entry with its covering test to [data-model.md](data-model.md#trusted-list) and `proofs/trusted-list.md` (constitution XI)
  Notes: third-party-crate specs, all opaque (`external_body`, no assumed behavior): `TaskId`, `ListId` (over `uuid::Uuid`), `Timestamp` (over `time::OffsetDateTime`), `TaskTitle` (over `String`, built with `unicode-segmentation`). `TaskStatus`, `Position`, `Task`, `StaleVersion`, `InvalidVersion` carry `verus_verify`. The statements use spec equality only, so no new TL entry. `Task` accessors are `verus_verify(dual_spec)` (closed spec): private fields cannot appear in a public `ensures`.
- [x] T016 [US1] Write the PR-1 statement on `Task::change_status` in `crates/domain/src/task.rs` per [data-model.md](data-model.md#proved-rules) PR-1 (stale → `Err` and unchanged; fresh below max → status set, version + 1, `updated_at = now`, other fields unchanged; at max → `Err` and unchanged), the first line of each clause ending in a `// FR-xxx` comment within 100 columns; with a stub body that always returns `Ok(())`, confirm `just verify-proofs` fails
  Notes (red, stub `Ok(())`): `postcondition not satisfied` for the clauses of `// FR-001`, `// FR-002`, `// FR-003` (`task.rs:231`, `:234`, ...); `25 verified, 3 errors` with the PR-2 and PR-3 stubs still in place. In the statement, versions compare through `.get()`.

### Implementation (green) for User Story 1

- [x] T017 [US1] Restore the real bodies of `Version::next`, `Version::new`, and `Task::change_status` in `crates/domain/src/task.rs` (behavior unchanged); `just verify-proofs` reports 0 errors; `just test` passes. Then apply `proofs/planted/us1_02-change-status-accepts-stale.patch` (from T018, or its draft), confirm the Verus error output shows the `// 001 FR-018` comment of the failed clause, and revert (FR-001, FR-002, FR-003, FR-007)
  Notes: real bodies back (`Version::new` as a `match` with a guard; `change_status` compares `expected.0.get()` and `self.version.0.get()` and matches on `next()`): `28 verified, 0 errors`; `just test` passes (mutation score 100%, 51 mutants). With `us1_02-change-status-accepts-stale.patch` applied, the error output names the clause `expected.get() != old(self).version().get() ==> ( // 001 FR-018, 002 FR-001` and `27 verified, 1 errors`; reverted. Each clause comment names the 001 requirement first, then the 002 requirement (bare FR numbers in `crates/domain` mean 001); planted-bug headers follow the same form.
- [x] T018 [P] [US1] Add planted bugs to `proofs/planted/`, named per data-model.md `Planted bug.name` and [contracts/just-verify.md](contracts/just-verify.md#planted-bug-files): `us1_02-change-status-accepts-stale.patch`, `us1_04-change-status-skips-version.patch`, `us1_05-change-status-ignores-max.patch`, `us2_03-version-next-off-by-two.patch`, `us1_05-version-next-max-inclusive.patch`, `us2_04-version-new-accepts-zero.patch`; `just verify-planted` rejects all 6 (FR-008)
  Notes: `just verify-planted` rejects all 6 (`postcondition not satisfied`); 49 s warm on 8 CPUs.
- [x] T019 [US1] Before the repository change: run `just test-repo` and `just test` and record that `status_cas.rs`, `us2_04_*`, and `us2_05_*` pass; add a query-plan test for `lock_task_for_status.sql` to `crates/repository/tests/query_plans.rs` and confirm it fails (file missing) (constitution III)
  Notes: before the change, `just test-repo` (10 binaries) and `just test` passed, including `status_cas.rs`, `us2_04_*`, `us2_05_*`. Red: `locking_a_task_for_a_status_change_is_index_backed` failed with `queries/lock_task_for_status.sql: No such file or directory`. `every_query_is_index_backed` now shares the helper `plan_node_types`.
- [x] T020 [US1] Add `crates/repository/queries/lock_task_for_status.sql` (task row by id and list id, `FOR UPDATE`) and rewrite `crates/repository/queries/update_task_status.sql` without the version predicate; `just lint` passes sqlfluff and squawk (research R3)
  Notes: `select_task.sql` is deleted: no code reads it after T021 (the stale path returns the locked read). `.sqlx/` lost 2 entries and gained 2. `just lint` passes sqlfluff and squawk.
- [x] T021 [US1] Rewrite `set_task_status_tx` in `crates/repository/src/pg_task_list_repository.rs`: idempotency claim → lock and read → `Task::change_status` → `Stale(task as read)` on `StaleVersion`, `NotFound` on no row, else write and complete; remove the old compare-and-set branch; run `just sqlx-prepare` to refresh `.sqlx/` (research R3, FR-006)
  Notes: `just test-repo` passes (10 binaries, new plan test green); `just sqlx-prepare` refreshed `crates/repository/.sqlx/`.
- [x] T022 [US1] Show the real path uses the proved decision: apply `proofs/planted/us1_02-change-status-accepts-stale.patch` to the working tree, confirm `us2_04_two_concurrent_changes_from_one_version_store_exactly_one` (`just test-repo`) and `us2_04_stale_if_match_is_412_task_changed_with_the_current_task` (`just test`) fail, then `git apply -R` and confirm `git diff -- crates/` shows only T021's change (FR-006)
  Notes: with the patch applied, `just test-repo` failed `us2_04_two_concurrent_changes_from_one_version_store_exactly_one`, `us2_05_change_and_change_back_then_a_change_from_the_first_version_is_rejected`, `a_412_leaves_no_key_row`, `random_interleavings_never_lose_an_update`. `just test` stopped earlier, at the domain tests (`interleaved_fresh_and_stale_changes`, `any_other_version_is_stale`), so `us2_04_stale_if_match_is_412_task_changed_with_the_current_task` was not reached; no recipe runs it alone. Patch reverted with `git apply -R`; stray `*.proptest-regressions` files from the failing runs were deleted.
- [x] T023 [US1] Run `just test`, `just test-repo`, `just build`, `just contract`, `just e2e`, and `just perf`; all pass, p95 ≤ 25 ms (SC-004; research R3 cost)
  Notes: `just test`, `just test-repo`, `just build`, `just contract`, `just e2e` (37 passed, 9 skipped), `just perf` (budgets p95 4.5 ms) pass; `just lint` and `just verify` pass (warm `just verify`: 77 s with 6 patches).

**Checkpoint**: US1 done: stale changes are proved to be rejected on the real path, and each
rule PR-1–PR-3 rejects its planted bugs (T018)

---

## Phase 4: User Story 2 - Version, position, and task-limit rules are proved (Priority: P2)

**Goal**: The position and 100-task rules are proved wherever domain code applies them

**Independent Test**: `just verify` passes; each planted bug of PR-4–PR-8 is rejected
([quickstart.md](quickstart.md) §2)

### Statements first (red) for User Story 2

- [x] T024 [US2] Port the trial statements for PR-4 `Position::new` (`crates/domain/src/task.rs`) and PR-5 `TaskList::can_add`, PR-6 `TaskList::next_position` (`crates/domain/src/task_list.rs`) per [data-model.md](data-model.md#proved-rules), replacing the literals with `SPEC_MAX_TASKS`, moving each `// FR-xxx` comment from the line above the clause to the end of the clause's first line (within 100 columns); with stub bodies, confirm `just verify-proofs` fails
  Notes: ported PR-4, PR-5, PR-6 with `SPEC_MAX_TASKS`; `TaskList::create` moved out of the verified `impl` block; `Position::get` and the `Task` accessors `list_id`, `position` gained `returns self.<name>()` (their exec result was unconstrained; needed by PR-8). Red (stubs `None`, `false`, `Err(ListFull)`): `postcondition not satisfied` at `task.rs:134` (`Position::new`, `// 001 FR-010, 002 FR-004`), `task_list.rs:46` (`can_add`, `// 001 FR-023, 002 FR-005`), `task_list.rs:65` (`next_position`); `35 verified, 3 errors`. Lines stay within 100 columns (`just rust-line-length`).
- [x] T025 [US2] Write the PR-7 `TaskList::add_task` and PR-8 `TaskList::restore` statements in `crates/domain/src/task_list.rs` per [data-model.md](data-model.md#proved-rules) (needs `vstd` `Vec` specs), `// FR-xxx` comments on the first line of each clause; with stub bodies, confirm `just verify-proofs` fails
  Notes: PR-7 on `add_task` and PR-8 on `restore`, with the closed spec fn `TaskList::task_seq` and the open spec fn `stored_tasks_valid` (both under `cfg(verus_only)` in `task_list.rs`). New type specs: `ListTitle`, `InvalidStoredData` (opaque, `verus_specs.rs`); `InvalidStoredData::new` is a trusted constructor. Red (stubs `Err(ListFull)` and `Err(InvalidStoredData::new("stub"))`): `postcondition not satisfied` at `task_list.rs:88` (`add_task`) and `:122` (`restore`); `39 verified, 5 errors` together with the PR-4 to PR-6 stubs. Trusted additions, in data-model.md: TL-10 (`Task::new` is `external_body`: its body reads `Version::INITIAL`, which has no Verus spec; it ensures the list and position it is given) and TL-11 (`assume_specification` for `<ListId as PartialEq>::eq`).

### Implementation (green) for User Story 2

- [x] T026 [US2] Restore the real bodies in `crates/domain/src/task.rs` and `crates/domain/src/task_list.rs`, keeping behavior; port the trial's `Position::new` `match` rewrite and the move of `TaskList::create` out of the verified `impl` block; `just verify-proofs` reports 0 errors; `just test` passes with coverage and mutation thresholds (FR-004, FR-005)
  Notes: real bodies back; `Position::new` uses the `match` rewrite. `restore` calls the new recursive `TaskList::first_stored_fault`: Verus loop invariants need an attribute on the loop, and `cfg_attr` on a statement is unstable (`macro attributes on expressions`). Behavior is the same (same checks, same order, same messages). `add_task` kept its body. `just verify-proofs`: `41 verified, 0 errors`; `just test` passes (coverage domain 99.2%, mutation score 100%: 57 caught, 0 missed).
- [x] T027 [P] [US2] Add planted bugs to `proofs/planted/`, named per data-model.md `Planted bug.name`: `us2_01-position-new-accepts-zero.patch`, `us2_02-can-add-admits-101st.patch`, `us2_01-next-position-skips-position.patch`, `us2_02-add-task-appends-when-full.patch`, `us2_05-restore-accepts-gap.patch`, `us2_05-restore-accepts-101.patch`; `just verify-planted` rejects all 12 patches so far; time a warm `just verify` locally and, if it exceeds 2 minutes, speed up `scripts/check-planted-bugs.sh` before the CI run (FR-008, SC-002, SC-005)
  Notes: 6 patches added; header function of the `accepts-gap` patch is `TaskList::first_stored_fault` (the helper that holds the check). `just verify-planted` rejects all 12. Timing: before the speedup, 12 patches in parallel worktrees took 87-93 s and warm `just verify` took 2 min 0.4 s (over SC-005). `scripts/check-planted-bugs.sh` now groups patches that target different functions, one Verus call per group (research R6, T027 entry). After: `just verify-planted` 30 s; warm `just verify` 55 s with 12 patches (verify-proofs about 25 s, verify-planted about 30 s). A harmless patch is reported `ACCEPTED` by the grouped path (checked by hand).
- [x] T028 [US2] Edge-case check: temporarily change `TaskList::MAX_TASKS` to 101 and confirm `just verify-proofs` fails (spec edge case "limit edited in one place"); revert
  Notes: with `MAX_TASKS = 101`, `just verify-proofs` failed (`postcondition not satisfied` at `task_list.rs:47` `can_add` and `:127` `add_task`); reverted to 100, `41 verified, 0 errors`.

**Checkpoint**: US2 done: all 8 rules proved, every rule has a planted bug

---

## Phase 5: User Story 3 - What is not proved is listed with its tests (Priority: P3)

**Goal**: One trusted list, checked in gate 1

**Independent Test**: the trusted-list tests pass; renaming a named test makes
`us3_02_every_named_test_exists` fail ([quickstart.md](quickstart.md) §6)

- [x] T029 [US3] Write `ui/tests/repo/trusted-list.test.ts` per [contracts/trusted-list.md](contracts/trusted-list.md#check-rules) and data-model.md `Trusted-list entry` fields: `us3_01_each_entry_states_assumption_reason_and_tests`, `us3_02_every_named_test_exists` (per data-model.md `Trusted-list entry.Covering tests`), `us3_03_every_rule_part_is_proved_or_listed`; confirm they fail with no `proofs/trusted-list.md` (FR-009, FR-010) Red: 3 of 3 failed with no `proofs/trusted-list.md` (vitest). Green after T030/T031.
- [x] T030 [US3] Write `proofs/trusted-list.md` with entries TL-1–TL-13 from [data-model.md](data-model.md#trusted-list) (TL-10–TL-12 per T042, TL-13 split from TL-7), plus any TL entry T015 added; `us3_01` and `us3_02` pass (FR-009) Done: 12 entries, all 19 named tests exist (grep checked); no TL entry added by T015. `us3_01`, `us3_02` green.
- [x] T031 [US3] Completeness review: map every part of 001 FR-010, FR-018, FR-023 to a rule PR-1–PR-8 or an entry TL-*, as the table `us3_03` reads, under the trusted list in `proofs/trusted-list.md`; `us3_03` passes; `just lint` passes (SC-003, FR-010) Done: 16 completeness rows; 3 of 3 green; `just lint` green.
  Review fix: the reason check had been widened to accept "SQL" and "HTTP layer and UI"; it now accepts only the contract's list. TL-4 → "I/O and SQL"; TL-7 split into TL-7 (`409`, HTTP layer) and TL-13 (UI keeps the text, UI); TL-10 keeps 001 FR-005, FR-010 and moves to the FR-010 "next position" row. Negative checks: a renamed covering test fails `us3_02` (`TL-7 names missing test …`); an unlisted reason fails `us3_01`. `just lint` passes.

**Checkpoint**: US3 done

---

## Phase 6: User Story 4 - The model check runs only when the model changes (Priority: P4)

**Goal**: Gate 4 runs on pull requests only when the formal model, CI, or justfile changes

**Independent Test**: the `us4_*` tests in `ui/tests/repo/ci-paths.test.ts` pass; on the pull
request, the `changes` job reasons match ([quickstart.md](quickstart.md) §8)

- [x] T032 [US4] Add filter `formal` (`formal/**`) to `.github/ci-paths.yml`; add input `FORMAL_CHANGED` and output `formal` (true on a push to main, on the `ci` filter, or on the `formal` filter) to `scripts/ci-decide.sh`; output `formal` from the `changes` job and run job `tlc` on `needs.changes.outputs.formal == 'true'` in `.github/workflows/ci.yml`; keep the `ci-ok` skip rule; update the reason text and `scripts/ci-summary.sh`; the `us4_*` tests pass; run `just actionlint`, `just zizmor`, and `just shellcheck` (research R9, FR-015, FR-016)
  Notes: red first (5 `us4_*` tests failed), then green (12 of 12 in `ci-paths.test.ts`; the existing "other gate jobs read heavy" test no longer lists `tlc`). `just actionlint`, `just zizmor`, `just shellcheck`, `just lint` exit 0. Committed as 955ac52.
- [x] T033 [US4] With the user's OK: push `002-proved-domain` and open a draft pull request against `main`
  Notes: pushed `002-proved-domain` (no force); draft PR https://github.com/Scrollout/tasklists/pull/2. No PR template exists.
- [x] T034 [US4] On that pull request, confirm from the `changes` job output that gate 4 is skipped and gate 10 runs for a Rust-only commit, and both run for a commit touching `.github/`; record the run IDs in the task notes (SC-006)
  Notes: `.github/` case shown: run 47592559042, `Decide` printed "CI configuration or justfile changed: every gate runs" (heavy, proofs, formal true); gates 4 and 10 both ran and passed. Rust-only case shown: run 47632240920 on probe PR #3 (one `.rs` line against `002-proved-domain`; closed unmerged, branch deleted), `Decide` printed "code changed: gates 2-3, 5-10 run" (formal false, proofs true); gate 4 skipped, gate 10 ran and passed, required check green.
  Notes: open. CI run 47590099246 (PR #2): `changes` job FAILED, so every gate was skipped and `ci-ok` failed; only gate 1 ran (success). Cause: `.github/workflows/ci.yml` step `Decide` holds the Verus output block and ends `} >> "$GITHUB_OUTPUT"scripts/ci-decide.sh` (introduced in 13868cb); the script never runs. Fix the step (move the `verus`/`rust`/`target` outputs to the `verify` job, call `scripts/ci-decide.sh` on its own line), then re-run. Remaining: gate 4 skipped and gate 10 run for a Rust-only change (this PR diff touches `.github/`, so every gate runs; the `us4_01` and `us1_08_rust_change_runs_gate_10` tests cover the Rust-only case locally); both run for a `.github/` change.

**Checkpoint**: US4 done

---

## Phase 7: Polish & Cross-Cutting Concerns

- [x] T035 [P] Update `AGENTS.md`: CI section (gate 10, path filters `proofs` and `formal`, decisions in `scripts/ci-decide.sh`, `just repo-checks` in gate 1), Static analyzers table (Verus row: scope `crates/domain`, config `justfile` pins and `proofs/`), Verus upgrade note (version, SHA-256, Rust toolchain, `vstd` change together; Dependabot does not track them), and a path-filter note (update `picomatch` in `ui/package.json` together with the `dorny/paths-filter` pin, so `ui/tests/repo/ci-paths.test.ts` matches CI) (research R7, R8) — done: AGENTS.md CI bullets, Verus row, upgrade note
- [x] T036 [P] Add `proofs/README.md`: what `planted/` and `trusted-list.md` hold, the `<scenario>-<rule>-<bug>.patch` naming, how to add a rule's planted bug, and how to run `just verify` — done: proofs/README.md
- [x] T037 Add a "Scenario → automated check" table to [quickstart.md](quickstart.md) covering all 21 acceptance scenarios: proofs plus scenario-named planted bugs (US1 #2, #4, #5; US2 #1–#5), `ui/tests/repo/` tests (US1 #1, #7, #8, #9, #10; US3 #1–#3; US4 #1–#3), and the inherited 001 tests for US1 #3 and #6 (same behavior as 001 US2 #4, so they keep their 001 names, e.g. `us2_04_*`; recorded in the plan's Principle III row) (constitution III) — done: quickstart §9, all 21 scenarios have a check
- [x] T038 Run every step of [quickstart.md](quickstart.md) and fix any drift — done except e2e and perf (steps 5, skipped): steps 2–4, 5 (test, test-repo), 6, 7 (image-check), 8 run; e2e and perf skipped (stop the app container); drift fixed in expected output of steps 2–4
- [x] T039 Confirm all gates pass on the 002 pull request; record gate 10 cold and warm times against SC-005 (2 runs)
  Notes: run 1 (cold): run 47592559042 on `c0f1fcf`, all gates and `CI result (required check)` pass; gate 10 `just verify` step 113 s with an empty Verus cache (restore step 0 s: cold). Run 2 (warm): run 47594114074 on `0a425f9`, all gates pass; cache restored in 6 s, `just verify` step 75 s. SC-005: cold job 144 s (limit 3 min), warm step 75 s (limit 2 min); the third clause (push-to-required-check growth ≤ 2 min) is not measured here.
- [x] T040 With the user's OK: remove the trial worktree (`git worktree remove .claude/worktrees/agent-a4664bf95b616a1dc`), delete branch `worktree-agent-a4664bf95b616a1dc`, the local branch `research-formal-methods`, and `~/.local/verus-trial/`
  Notes: removed the trial worktree (its uncommitted trial diff, superseded by the committed 002 code, was saved outside the repo first), deleted branch `worktree-agent-a4664bf95b616a1dc` (no commits outside `main`), and removed `~/.local/verus-trial/` (178 MB; nothing in the justfile, scripts, or CI reads it; `just verify-proofs` still 41 verified, 0 errors). `research-formal-methods` (commit `31d538c`, 8 research reports found on no other branch) pushed to `origin` as an archive, then deleted locally.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none; T003–T005 after T001; T004 after T003; T007 after T002 and T005;
  T008 after T004 and T007
- **Foundational (Phase 2)**: after Setup; T010 after T009; T012 after T011; T013 after T012
- **US1 (Phase 3)**: after Foundational (T003–T005 test US1 #9 and #10 but run in Setup,
  because the tooling they test is shared)
- **US2 (Phase 4)**: after Foundational; T025 builds on the type specs of T015, so it starts
  after T015
- **US3 (Phase 5)**: after Foundational; its entries name tests that exist since 001, so T029
  and T030 can run in parallel with US1 and US2; T031 after US1 and US2
- **US4 (Phase 6)**: after Foundational (it edits the same CI files as T011–T013); T034 after
  T033
- **Polish (Phase 7)**: after the stories it documents; T039 after all stories and T033

### Within Each User Story

- Statement with a stub body (red) before the real body (green)
- Repository-level test (red) before the script or config it checks (green)
- Planted bugs after the rule is green
- US1: repository rewrite (T020–T021) only after the safety net is recorded (T019)

### Parallel Opportunities

- T002, T005, and T006 (different files)
- T018 (patches) while T019 runs the safety net
- T027 (patches) while T028 runs
- US3 (T029–T030) alongside US1 or US2
- T035 and T036

---

## Parallel Example: User Story 1

```text
After T017 (rules green):
  T018 [P] [US1] planted bugs in proofs/planted/
  T019       [US1] record the safety net and add the failing query-plan test
```

## Parallel Example: User Story 3 alongside User Story 2

```text
After Phase 2:
  T024–T028 [US2] crates/domain/src/task.rs, task_list.rs, proofs/planted/
  T029–T030 [US3] ui/tests/repo/trusted-list.test.ts, proofs/trusted-list.md
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1 and Phase 2: `just verify` green with zero rules, gate 10 in CI, CI decisions tested
2. Phase 3: stale-change rule proved and used by real status changes
3. **Stop and validate**: [quickstart.md](quickstart.md) §2, §3, §5

### Incremental Delivery

1. US1 → the rule gate 7 missed is proved (MVP)
2. US2 → the remaining FR-010 and FR-023 rules
3. US3 → the trusted list in gate 1
4. US4 → TLC only when the model changes
5. Polish → docs, scenario map, CI timings, cleanup

## Notes

- Commit only when the user runs `/speckit-git-commit`; push only with the user's OK
- No new Python; scripts are Bash and pass ShellCheck; repository checks are TypeScript
- Run tests only through `just` recipes
- Stop at any checkpoint to validate a story independently

---

## Phase 8: Convergence

- [x] T041 Delete the two stray `tail_line=${output##*$'\n'}` lines above the shebang (lines 1-2) of `scripts/check-planted-bugs.sh`; the shebang MUST be line 1; `just shellcheck` and `just verify-planted` pass per constitution III (contradicts)
- [x] T042 Extend the T030 scope: `proofs/trusted-list.md` MUST also carry TL-10 (`Task::new` external_body) and TL-11 (`ListId` `PartialEq::eq` assumption) from data-model.md, plus a new entry for the trusted constructor `InvalidStoredData::new` (`errors.rs`, external_body) with its covering test; add it to data-model.md `Trusted list` first; `us3_01`, `us3_02`, and `us3_03` pass per Constitution XI (partial)
  Notes: data-model.md `Trusted list` gains TL-12 (`InvalidStoredData::new`, covered by `restore_rejects_more_tasks_than_the_limit`, `restore_rejects_positions_that_are_not_one_to_n`); T030 now names TL-1–TL-12. TL-8, TL-10, TL-11 gave "Assumed, not proved", which is not an allowed reason, so `us3_01` would reject them: TL-8 → "Assumed library fact"; TL-10–TL-12 → "Trusted code", a reason added to contracts/trusted-list.md (own code marked `external_body` or derived). TL-10 named 001 FR-004 (list title length); corrected to FR-005, FR-010. `us3_01`–`us3_03` run when T029–T031 land.
- [x] T043 Fix the swapped 001/002 requirement numbers in the PR-4–PR-8 clause comments and the six `us2_*` planted-bug headers (position: 001 FR-010, 002 FR-004; task limit: 001 FR-023, 002 FR-005); wrap the second `restore` clause to stay within 100 columns. Notes: with `us2_02-can-add-admits-101st.patch` the error prints `// 001 FR-023, 002 FR-005`; with `us2_01-position-new-accepts-zero.patch` it prints `// 001 FR-010, 002 FR-004`; `just verify`: 41 verified, 0 errors, 12 of 12 planted bugs rejected.

## Phase 9: Convergence

- [x] T044 Fix the grouped runner so one patch's error cannot reject another: `TaskList::first_stored_fault` follows `restore` with no blank line (`crates/domain/src/task_list.rs:150-151`), so `function_range` (`scripts/check-planted-bugs.sh`, walks up to the previous blank line) returns a range that includes all of `restore`; both `us2_05-restore-*` patches share one group, so an error from `accepts-101` (in `restore`) can report `accepts-gap` as rejected. Add a blank line before the doc comment of `first_stored_fault`, make `function_range` start at the item's doc comment or attributes instead of the previous blank line, and add a case to `ui/tests/repo/planted-runner.test.ts` (run by `just repo-checks`; the grouped path needs a stub proof command that reports an error inside only one patch's function) with two same-group patches where only one is caught, per FR-008 and Constitution XI (partial)
  Notes: red first: `us1_07_error_in_one_function_does_not_reject_a_patch_of_the_next_function` (`ui/tests/repo/planted-runner.test.ts`) feeds both `us2_05` patches to the grouped path with a stub `VERUS_CMD` that reports one error inside `restore`; before the fix the runner exited 0 and reported both patches rejected. Fix: `function_range` starts at the first doc comment or attribute line above the `fn` line (`    }` of the previous method stops it), and a blank line now separates `restore` and `first_stored_fault`. New test hook `VERUS_CMD` (grouped path only). After: 4 of 4 runner tests pass; `just verify` 41 verified, 0 errors, 12 of 12 rejected, 60 s warm; `just lint` passes.
- [x] T045 Fix the `Decide` step of `.github/workflows/ci.yml`: since `13868cb` it held a stray copy of the `verify` job's Verus pins block, ending `} >> "$GITHUB_OUTPUT"scripts/ci-decide.sh`, so the decide script never ran (run 47590099246: `changes` failed, every gate skipped). Add `ui/tests/repo/workflow-invariants.test.ts` (pattern: docker/docker-agent `scripts/workflow-lint.sh`) and list it in AGENTS.md. Notes: red first: `every_script_a_workflow_runs_is_its_own_word_and_exists` and `the_decide_step_runs_ci_decide` failed on the glued line; after `run: scripts/ci-decide.sh` both pass with `ci-paths.test.ts` (14 of 14); `just lint` passes.
- [x] T046 Make the planted-bug runner read colored Verus output: CI sets `CARGO_TERM_COLOR=always`, so `error` and `-->` lines start with color codes and run 47591153935 reported all 12 planted bugs ACCEPTED (gate 10 failed; the proofs passed). `scripts/check-planted-bugs.sh` runs Verus with `CARGO_TERM_COLOR=never` and strips color codes before reading errors. Notes: red first: `us1_07_colored_verus_errors_still_reject_the_planted_bug` (stub prints colored output) reported ACCEPTED; after the fix 5 of 5 runner tests pass; `CARGO_TERM_COLOR=always just verify`: 41 verified, 0 errors, 12 of 12 rejected (reproduced ACCEPTED before the fix); `just shellcheck`, `just lint` pass.
- [x] T047 Move the TLA+ model to the project-level `formal/` (constitution Principle V, v3.6.0): `git mv specs/001-tasklists-tracer/formal formal`; `just tlc` checks every `formal/*.tla` with a same-name `.cfg` (missing `.cfg` fails); `compose.yaml` profile `tlc` mounts `./formal:/formal:ro`; filter `formal` is `formal/**` and `code` excludes `!formal/**` so a model-only change runs gate 4 and no heavy gate; AGENTS.md, 001 and 002 docs, and `ci-summary.sh` name `formal/`. Notes: red first: `formal-model.test.ts` (new; `formal_01`, `formal_03`, `formal_04`) and `us4_02` (now also asserts `heavy` is false for a model change) failed on the old layout (4 failed, 12 passed); after: 16 of 16 pass; `just tlc`: 1,914,854 states generated, 235,712 distinct, depth 21, no error
- [x] T048 Make gate 9 stable: measure `main` and the pull request on the same runner. CI run 47635109421 failed the same commit with +3 ms, then with +90-110% on every timing metric (memory and sizes flat), because the stored `perf-budgets` baseline came from a different runner; four of six recent runs failed falsely. `scripts/perf-baseline.sh` pulls gate 6's image of the last successful `main` run (`:sha-<sha>`) and exports `PERF_BASELINE_IMAGE`; `just perf` measures it (`perf-measure`, fresh database), then the pull request image, then runs the unchanged `scripts/compare-budgets.sh` (10% / 1 ms rules). If the pull fails (fork without package read): fallback to the stored artifact, logged and shown in the job summary; a push to `main` measures alone and still stores the artifact. Constitution VII unchanged (it names the `main` baseline, not an artifact). Notes: red first: `ui/tests/repo/perf-baseline.test.ts` (6 tests: stub `gh` and `docker`, justfile and workflow wiring) failed with no script and no recipe; after: 6 of 6 pass. Gate 9 now runs the load suite twice (measured: 219 s in run 47592559042 → 402 s in run 47636767858, about 3 min more).
