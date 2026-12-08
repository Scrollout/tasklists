---

description: "Task list for feature 005-verus-pilot"
---

# Tasks: Verus Pilot for Pure API Code

**Input**: Design documents from `/specs/005-verus-pilot/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Required. FR-004 requires example tests of every stated case on the unchanged code,
before any change to `unreadable` or `percent_decode`; they pin behavior, so they pass on first
run (spec Assumptions). Constitution III and XI: each Verus statement comes first and MUST fail
on the old body before the rewrite (research R8). Each planted bug is a standing test of its
rule. Repository-level checks are Vitest tests in `ui/tests/repo/`, written first and failing
first. The 11 tests of `crates/api/tests/static_files.rs` stay green before and after.

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US3)

## Path Conventions

Rust workspace at the repository root (`crates/*`), scripts in `scripts/`, repository-level
checks in `ui/tests/repo/` (Vitest, run by `just repo-checks` in `just lint`), proof artifacts
in `proofs/` ([plan.md](plan.md#source-code-repository-root)). Start each shell with
`export PATH="$HOME/.cargo/bin:$PATH"`. All build output goes under `target/` on disk; never set
`CARGO_TARGET_DIR` or any work folder to `/tmp` (FR-010). Where a task says "port from the
spike": use `target/spike-005.diff` (untracked, research Evidence) as the starting point;
[data-model.md](data-model.md) wins where they differ. Do not commit, push, or merge.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the baseline at commit `12d34bb` before any change

- [X] T001 Run `just verus-tools` then `just verify` on the unchanged tree; expect `41 verified, 0 errors` for `domain` and 12 `rejected` lines from `scripts/check-planted-bugs.sh` (build output in `target/verus`, `target/planted/`); if either differs: stop and report
- [X] T002 [P] Run `cargo test -p api --test static_files`; expect 11 passed (SC-003 baseline for `crates/api/tests/static_files.rs`)
- [X] T003 [P] Confirm `target/spike-005.diff` exists and read it next to research R2–R5; if it is missing: work from [data-model.md](data-model.md) and [research.md](research.md) alone

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Pin current behavior (FR-004), teach gate 10 a second crate and top-level functions (research R5), and give `api` the Verus setup of `domain` (research R1)

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

### Example tests on the unchanged code (FR-004, US3.1)

- [X] T004 Add `#[cfg(test)] mod tests` at the end of `crates/api/src/static_files.rs` with a helper `fn decode(segment: &str) -> Vec<u8> { percent_decode(segment) }` (the only line that changes when the signature becomes `&[u8]`, research R2) and one test per case of US1 scenarios 2–5 named after the scenario (e.g. `us1_02_hex_escapes_decode_in_either_case`, `us1_03_plus_and_one_hex_digit_decodes`, `us1_04_incomplete_or_non_hex_escapes_are_kept`, `us1_05_a_kept_percent_starts_the_next_escape_and_no_byte_is_decoded_twice`); cases and expected bytes from data-model.md, section Example tests
- [X] T005 Add to the same `mod tests` in `crates/api/src/static_files.rs` one test per case of US2 scenarios 1–7 named after the scenario (e.g. `us2_01_a_4096_byte_path_is_unreadable`, `us2_02_a_4095_byte_path_depends_on_its_segments`, `us2_03_255_decoded_bytes_are_readable`, `us2_04_256_decoded_bytes_are_unreadable`, `us2_05_nul_bytes_are_unreadable`, `us2_06_a_decoded_slash_does_not_split_a_segment`, `us2_07_empty_segments_are_readable`); cases from data-model.md, section Example tests; build long paths from repeated segments so each length is exact (e.g. 4095 and 4096 bytes)
- [X] T006 Run `cargo test -p api --lib static_files::tests` and `cargo test -p api --test static_files` on the unchanged function bodies; expect every example test and 11 of 11 to pass (quickstart step 1); if an example test fails: fix the test, not the code (it pins behavior at `12d34bb`)

### Gate 10 runner: second crate and top-level functions (research R5)

- [X] T007 Add tests to `ui/tests/repo/planted-runner.test.ts`, fake Verus output through `VERUS_CMD` as the existing `us1_07_*` tests do: `us3_05_error_in_a_top_level_function_rejects_its_planted_bug` (header function `escape_value` without `::`, error line inside the top-level `fn`), `us3_05_error_outside_a_top_level_function_does_not_reject_it`, and `us3_05_missing_verus_packages_fails_with_its_name` (message from contracts/just-verify.md); run `cd ui && npx vitest run tests/repo/planted-runner.test.ts` → the new tests fail
- [X] T008 Change `scripts/check-planted-bugs.sh` per contracts/just-verify.md: require `VERUS_PACKAGES` and pass one `-p` per entry to `cargo verus focus -F verus` (replaces the fixed `-p domain` at the Verus call); extend `function_range` so a header function without `::` matches a top-level `fn <name>` from its first doc-comment or attribute line to the first line that is `}`; take the `PROOF_CMD` module from `crates/<crate>/src/<module>.rs` for any crate; update the header comment; T007 tests pass and `just shellcheck` is clean
- [X] T009 Add `verus_packages := "domain api"` next to `verus_target_dir` in `justfile`; in `verify-proofs` build the `-p` list from it; in `verify-planted` export `VERUS_PACKAGES={{verus_packages}}` (contracts/just-verify.md, Recipes); `just verify-planted` still rejects the 12 `domain` patches
- [X] T010 [P] Allow `api` → `vstd` (optional only) in `scripts/check-layers.sh`: the allow condition at line 49 and the comment at line 6 and the error message at line 52; `domain` stays the only crate on `verus-trusted` (plan, Constitution Check, Principle IV row)

### `api` Verus setup (research R1, R3)

- [X] T011 In `crates/api/Cargo.toml` add `vstd = { version = "=0.0.0-2026-11-29-0413", optional = true }` with the proof-code comment of `crates/domain/Cargo.toml`, a `[features]` entry `verus = ["dep:vstd", "domain/verus"]`, and `[package.metadata.verus] verify = true`; run `cargo metadata --format-version 1 > /dev/null` so `Cargo.lock` records the new optional dependency
- [X] T012 In `crates/api/src/lib.rs` add `#![cfg_attr(verus_only, feature(stmt_expr_attributes, proc_macro_hygiene))]` after `#![forbid(unsafe_code)]` and the `#[cfg(verus_only)]` vstd prelude import as in `crates/domain/src/lib.rs` lines 8–12 (research R3)
- [X] T013 Check the foundation: `just verify-proofs` prints `domain` then `api`, each `N verified, 0 errors` (`api` has nothing to verify yet); `just lint` passes (Clippy, `check-layers.sh`, `just repo-checks` incl. `shipped-build.test.ts`); `cargo tree -p api -e normal | grep -c vstd` prints 0

**Checkpoint**: Behavior is pinned, gate 10 checks two crates and top-level functions, `api` builds under Verus

---

## Phase 3: User Story 1 - Segment decoding is proved for every input (Priority: P1) 🎯 MVP

**Goal**: A machine-checked proof of the decode rule PR-9 (005 FR-001) for every segment; a broken decode fails gate 10 and names 005 FR-001

**Independent Test**: `just verify-proofs` passes; `just verify-planted` rejects `us1_02-percent-decode-advances-two.patch` and `us1_03-escape-value-drops-plus.patch`; moving one of them into the tree makes Verus fail with `// 005 FR-001` on the error line

### Statements first (red)

- [X] T014 [US1] Add `#[cfg(verus_only)] verus! { … }` at the end of `crates/api/src/static_files.rs` (before `mod tests`) with the spec functions `is_hex`, `hex_value`, `spec_escape`, `spec_decode_from`, and `spec_decode`, per data-model.md, section Spec functions; each states FR-001 as written, not the loop (research R4)
- [X] T015 [US1] Mark `percent_decode` for proof with `#[cfg_attr(verus_only, verus_verify)]` and `#[cfg_attr(verus_only, verus_spec(r => ensures r@ == spec_decode(segment@), // 005 FR-001))]` on the unchanged body in `crates/api/src/static_files.rs`; run `just verify-proofs` → it fails in `static_files.rs` (calls without a Verus specification, e.g. `u8::from_str_radix`); keep the error text for the report (quickstart step 2)

### Rewrite (green)

- [X] T016 [US1] Add `hex_digit(byte: u8) -> Option<u8>` and `escape_value(first: u8, second: u8) -> Option<u8>` in `crates/api/src/static_files.rs` with the `ensures` of data-model.md (PR-9 `escape_value` row, helper table `hex_digit` row), each line ending `// 005 FR-001`; name radix 16 and letter offset 10 as constants (research R2, Principle IX); port from the spike
- [X] T017 [US1] Rewrite `percent_decode(segment: &[u8]) -> Vec<u8>` in `crates/api/src/static_files.rs` as one `while` loop over `escape_value`, with loop `invariant`/`decreases` in `#[cfg_attr(verus_only, verus_spec(…))]` and hints in `#[cfg(verus_only)] proof! { … }` (research R3); change the caller in `unreadable` to `percent_decode(segment.as_bytes())` and the test helper of T004 to `percent_decode(segment.as_bytes())`; no other behavior change
- [X] T018 [US1] Add `escape_value_matches_from_str_radix_for_every_byte_pair` to `mod tests` in `crates/api/src/static_files.rs`: for all 65,536 `(first, second)` pairs, `escape_value(first, second)` equals the old expression `std::str::from_utf8(&[first, second]).ok().and_then(|p| u8::from_str_radix(p, 16).ok())` (research R2)
- [X] T019 [US1] Run `just verify-proofs` → `api` reports `N verified, 0 errors`; run `cargo test -p api --lib static_files::tests`, `cargo test -p api --test static_files`, and `cargo clippy -p api --all-targets -- -D warnings` → all pass (US1.1, US3.2)

### Planted bugs (US1.7, FR-006)

- [X] T020 [P] [US1] Create `proofs/planted/us1_03-escape-value-drops-plus.patch`: header `# PR-9 · escape_value · 005 FR-001: + and one hex digit give None`, then the `git diff` of that change to `crates/api/src/static_files.rs` (data-model.md, Planted bugs)
- [X] T021 [P] [US1] Create `proofs/planted/us1_02-percent-decode-advances-two.patch`: header `# PR-9 · percent_decode · 005 FR-001: after an escape, move 2 bytes, not 3`, then the `git diff` of that change to `crates/api/src/static_files.rs`
- [X] T022 [US1] Run `just verify-planted` → 14 `rejected` lines, exit 0; apply one of the two patches by hand, run `just verify-proofs`, confirm the error line shows `// 005 FR-001`, then revert it (quickstart step 4, FR-007)
  - Note (T022 run): the first `just verify-planted` read both `api` patches as ACCEPTED; run alone, both were rejected. A Verus error in `domain` stops Cargo before it checks `api`, which depends on it, so groups now hold patches of one crate only (`scripts/check-planted-bugs.sh`, test `us3_05_patches_of_two_crates_never_share_a_verus_call`)

**Checkpoint**: PR-9 is proved and guarded by 2 planted bugs; behavior is unchanged

---

## Phase 4: User Story 2 - The readability decision is proved for every path (Priority: P2)

**Goal**: A machine-checked proof of the readability rule PR-10 (005 FR-002) for every path, with one planted bug per boundary (255 decoded bytes, 4096 raw bytes, byte 0)

**Independent Test**: `just verify-proofs` passes; `just verify-planted` rejects the 3 `us2_*` patches of this feature; each error line shows `// 005 FR-002`

### Statements first (red)

- [X] T023 [US2] Add to the `verus!` block of `crates/api/src/static_files.rs` the spec items `SPEC_MAX_SEGMENT_BYTES`, `SPEC_MAX_PATH_BYTES` (each with a `// 005 FR-002` comment; research R4, 002 R5), `is_segment`, `bad_segment`, and `spec_unreadable`, per data-model.md, section Spec functions; `spec_unreadable` quantifies over segments (`exists a, b`), not over the loop
- [X] T024 [US2] Mark `unreadable` for proof with `verus_verify` and `verus_spec(r => ensures r == spec_unreadable(path@ as bytes), // 005 FR-002)` on the unchanged body in `crates/api/src/static_files.rs`; run `just verify-proofs` → it fails (`str::split`, `Iterator::any` have no Verus specification, research R2); keep the error text

### Rewrite (green)

- [X] T025 [US2] Add `segment_end(path: &[u8], index: usize) -> usize` and `contains_zero(bytes: &[u8]) -> bool` in `crates/api/src/static_files.rs` with the `ensures` of data-model.md (helper table), each `contains_zero` loop with its `invariant`; port from the spike
- [X] T026 [US2] Rewrite `unreadable(path: &str) -> bool` in `crates/api/src/static_files.rs`: length check against `MAX_PATH_BYTES`, then one loop over segments with `segment_end`, `percent_decode`, and `contains_zero`, with loop invariants and the `proof!` hints that link the loop to `spec_unreadable` (research R3, R4); loops only, no recursion (constant stack, research R3)
- [X] T027 [US2] Run `just verify-proofs` → `api` reports `N verified, 0 errors`; run `cargo test -p api --lib static_files::tests`, `cargo test -p api --test static_files`, and `cargo clippy -p api --all-targets -- -D warnings` → all pass (US2, US3.2)

### Planted bugs (US2.8, FR-006)

- [X] T028 [P] [US2] Create `proofs/planted/us2_01-unreadable-path-over-4096.patch`: header `# PR-10 · unreadable · 005 FR-002: a path of exactly 4096 bytes is readable` (`>=` → `>` on the path limit), then the `git diff` of that change to `crates/api/src/static_files.rs`
- [X] T029 [P] [US2] Create `proofs/planted/us2_03-unreadable-segment-at-255.patch`: header `# PR-10 · unreadable · 005 FR-002: a segment of exactly 255 decoded bytes is unreadable` (`>` → `>=` on the segment limit; contracts/just-verify.md header example), then the `git diff`
- [X] T030 [P] [US2] Create `proofs/planted/us2_05-unreadable-ignores-nul.patch`: header `# PR-10 · unreadable · 005 FR-002: a segment that decodes to byte 0 is readable` (byte-0 check removed), then the `git diff`
- [X] T031 [US2] Run `just verify-planted` → 17 `rejected` lines (12 `domain`, 5 `api`), exit 0; for one `us2_*` patch apply it by hand, run `just verify-proofs`, confirm `// 005 FR-002` on the error line, then revert (FR-007)

**Checkpoint**: PR-9 and PR-10 are proved; 5 planted bugs guard them; behavior is unchanged

---

## Phase 5: User Story 3 - The pilot keeps behavior and lists what is not proved (Priority: P3)

**Goal**: One trusted list names every unproved part of the static-path decision with its covering test; docs name `crates/api` for gate 10; no proof code ships

**Independent Test**: `just repo-checks` passes (`trusted-list.test.ts`, `planted-runner.test.ts`, `shipped-build.test.ts`); every test named by TL-14–TL-16 exists and passes; the example tests and the 11 integration tests pass

### Trusted list (FR-005, SC-005)

- [X] T032 [US3] Change `ui/tests/repo/trusted-list.test.ts` per contracts/trusted-list.md, Check rules: expect the `Requirement` header in both tables, read the `PR-<n>` catalogs of `specs/002-proved-domain/data-model.md` and `specs/005-verus-pilot/data-model.md`, and require completeness rows for `001 FR-010`, `001 FR-018`, `001 FR-023`, `005 FR-001`, `005 FR-002`; run `cd ui && npx vitest run tests/repo/trusted-list.test.ts` → it fails on the unchanged list
- [X] T033 [US3] Update `proofs/trusted-list.md` per contracts/trusted-list.md: rename the entries table's 3rd column and the completeness table's 1st column to `Requirement`; prefix the 13 existing values with `001 `; add rows TL-14, TL-15, TL-16 and the 5 completeness rows from data-model.md, section Trusted-list entries; T032 passes

### Docs (Tooling parity)

- [X] T034 [P] [US3] Update `proofs/README.md`: gate 10 checks `crates/domain` and `crates/api` (`verus_packages` in the justfile); a patch header may name a top-level function (`name`) or a method (`Type::name`); list the 5 new patches with their rules (data-model.md, Planted bugs)
- [X] T035 [P] [US3] Update `AGENTS.md`: the CI gate 10 line (line 42) and the Verus row of the static-analyzer table (line 85) name `crates/api` next to `crates/domain`; the Verus upgrade line (line 97) names the `vstd` pin in `crates/domain/Cargo.toml` and `crates/api/Cargo.toml` (research R7)

### Behavior, shipped build, build output (FR-003, FR-004, FR-010)

- [X] T036 [US3] Run `cargo test -p api --lib static_files::tests`, `cargo test -p api --test static_files`, `cargo tree -p api -e normal | grep -c vstd` (expect 0), and `just repo-checks` (expect `shipped-build.test.ts`, `trusted-list.test.ts`, `planted-runner.test.ts` to pass) (US3.1–US3.4, SC-003, SC-004)
- [X] T037 [US3] Run `grep -n "tmp\|mktemp\|TMPDIR" scripts/verus-tools.sh scripts/check-planted-bugs.sh` and the `verify*` recipes of `justfile`; expect no match (research R9, SC-006)

**Checkpoint**: All three stories are complete and checked independently

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Full gates and the quickstart

- [X] T038 Run `just verify` warm and record the time; expect exit 0 and ≤ 2 min (plan Performance Goals; spike 27.6 s for proofs)
- [X] T039 Run `just lint` and `just test`; expect both to pass (gates 1–3, Tooling parity)
- [X] T040 Run every step of `specs/005-verus-pilot/quickstart.md` in order; fix any step whose output differs from its "Expected" line in the code or in `quickstart.md`, whichever is wrong per the evidence
- [X] T041 Fill the scenario-to-check map below with the final test and patch names; every acceptance scenario of spec.md names at least one check (constitution III)
- [X] T042 After the maintainer pushes the branch (their explicit word only): read gate 10 of the pull-request run in CI, confirm it ran `api` proofs and 17 planted bugs, and record the cold gate 10 time in `specs/005-verus-pilot/research.md` R7
  Result (2026-12-08): 005 was rebased onto 004 and fast-forwarded into `004-rust-test-hardening` (owner: "merge it locally, without PR"); pushed in draft PR #7. CI run 47949096349 on `ab2f555`, gate 10: pass; "41 verified, 0 errors" and "20 verified, 0 errors"; 17 of 17 planted bugs rejected (12 of `domain`, 5 of `api`). Job time 4 min 55 s with a Verus cache hit on a restore key, so not a cold time (R7).

---

## Scenario-to-check map (constitution III)

| Scenario | Check |
|----------|-------|
| US1.1 | `just verify-proofs`: `api` 20 verified, 0 errors (T019, T027); gate 10 in CI (T042) |
| US1.2–US1.5 | `us1_02_hex_escapes_decode_in_either_case`, `us1_03_plus_and_one_hex_digit_decodes`, `us1_04_incomplete_or_non_hex_escapes_are_kept`, `us1_05_a_kept_percent_starts_the_next_escape_and_no_byte_is_decoded_twice` (T004); PR-9 `ensures` of `percent_decode`, `escape_value`, `hex_digit` (T015–T017) |
| US1.6 | PR-9 `ensures r.len() <= segment.len()` of `percent_decode` (T017) |
| US1.7 | `us1_02-percent-decode-advances-two.patch`, `us1_03-escape-value-drops-plus.patch` (T020–T022) |
| US2.1–US2.7 | `us2_01_a_4096_byte_path_is_unreadable` … `us2_07_empty_segments_are_readable` (T005); PR-10 `ensures` of `unreadable`, `segment_end`, `contains_zero` (T023–T026) |
| US2.8 | `us2_01-unreadable-path-over-4096.patch`, `us2_03-unreadable-segment-at-255.patch`, `us2_05-unreadable-ignores-nul.patch` (T028–T031) |
| US3.1, US3.2 | Example tests and `crates/api/tests/static_files.rs` before (T006) and after (T019, T027, T036); `escape_value_matches_from_str_radix_for_every_byte_pair` (T018) |
| US3.3 | `shipped-build.test.ts` `us1_09_shipped_build_has_no_proof_code` (T013, T036) |
| US3.4 | `trusted-list.test.ts` (T032, T033) |
| US3.5 | `planted-runner.test.ts`: `us3_05_error_in_a_top_level_function_rejects_its_planted_bug`, `us3_05_error_outside_a_top_level_function_does_not_reject_it`, `us3_05_missing_verus_packages_fails_with_its_name` (T007), `us3_05_patches_of_two_crates_never_share_a_verus_call` (T022); `just verify-planted` 17 rejected (T031) |
| US3.6 | `ci-paths.test.ts` (path filter `proofs` matches `crates/**/*.rs`) and T042 |
| US3.7 | T037 |

US1.6 (decoded length ≤ segment length): if the PR-9 `ensures` does not imply it directly, add `ensures r.len() <= segment.len()` with `// 005 FR-001` in T017.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies
- **Foundational (Phase 2)**: depends on Setup; blocks all stories. T004–T006 run before any change to the two functions (FR-004)
- **US1 (Phase 3)**: depends on Phase 2
- **US2 (Phase 4)**: depends on Phase 2 and on T017 (`unreadable` calls the rewritten `percent_decode`, and PR-10 uses `spec_decode` from T014)
- **US3 (Phase 5)**: T032–T035 depend on Phase 2 only; T036–T037 depend on US1 and US2
- **Polish (Phase 6)**: depends on all stories

### Within Each Story

- Statement before rewrite; the statement fails on the old body first (T015 before T016–T017; T024 before T025–T026)
- Rewrite and green proof before the planted bugs (the patches are diffs against the proved code)
- `trusted-list.test.ts` change (T032) before `proofs/trusted-list.md` (T033)
- `planted-runner.test.ts` change (T007) before `check-planted-bugs.sh` (T008)

### Parallel Opportunities

- T002, T003 in Phase 1
- T010 next to T007–T009 (different file)
- T020, T021 (two patch files); T028, T029, T030 (three patch files)
- T032–T035 (US3 docs and list) in parallel with US1 or US2 once Phase 2 is done; T034 and T035 also in parallel with each other
- Tasks in `crates/api/src/static_files.rs` (T004, T005, T014–T018, T023–T026) are sequential: one file

---

## Parallel Example: User Story 2

```bash
# After T027 is green, create the three planted bugs together:
Task: "Create proofs/planted/us2_01-unreadable-path-over-4096.patch"
Task: "Create proofs/planted/us2_03-unreadable-segment-at-255.patch"
Task: "Create proofs/planted/us2_05-unreadable-ignores-nul.patch"

# While US1 or US2 runs, on other files:
Task: "Update proofs/README.md"
Task: "Update AGENTS.md gate 10 and Verus lines"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1: confirm the baseline
2. Phase 2: example tests green on the old code; runner and `api` setup
3. Phase 3: PR-9 proved, 2 planted bugs rejected
4. **STOP and VALIDATE**: `just verify`, example tests, 11 integration tests

### Incremental Delivery

1. Setup + Foundational → behavior pinned, gate 10 ready for `api`
2. US1 → decode proved (MVP)
3. US2 → readability proved
4. US3 → trusted list and docs complete
5. Polish → full gates; CI run after the maintainer pushes

---

## Notes

- [P] tasks = different files, no dependencies
- Proof annotations sit behind `cfg(verus_only)` and the `verus` feature; plain builds and Clippy never see them (research R3, constitution XI)
- If a rewrite breaks an example test: fix the rewrite, never the test (the tests pin `12d34bb`)
- If a code change stops a planted patch from applying: regenerate the patch (`git diff` of the bug, header line kept) (AGENTS.md, CI)
- Do not commit, push, or merge without the maintainer's explicit word
