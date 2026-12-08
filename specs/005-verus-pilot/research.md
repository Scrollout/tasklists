# Research: Verus Pilot for Pure API Code

Feature: [spec.md](spec.md) · Plan: [plan.md](plan.md)

**Evidence**: a spike on 2026-12-07 in a scratch worktree of commit `12d34bb` under `target/`
(removed after the run; its diff is kept, untracked, at `target/spike-005.diff`). Verus release
`0.2026.11.29.f823b28`, Rust `1.100.0` for Verus, Rust `1.100.1` for the product build. Build
output went to `target/spike-target` and `target/spike-verus`, on disk.

Spike results:

| Check | Result |
|-------|--------|
| `cargo verus focus -F verus -p api` (loop rewrite) | `14 verified, 0 errors` |
| `cargo verus focus -F verus -p domain -p api` | `41 verified, 0 errors` and `14 verified, 0 errors`; 27.6 s warm |
| 5 planted bugs (research R5) | 5 rejected; each error inside the patched function |
| `cargo test -p api --test static_files` on the rewrite | 11 passed |
| Rewrite vs `u8::from_str_radix(pair, 16)` on every byte pair | 65,536 pairs equal |
| Rewrite vs old `percent_decode` and `unreadable` | 579,194 strings equal (every string of up to 5 symbols from `%`, `+`, `-`, `0`, `9`, `a`, `f`, `A`, `F`, `g`, `/`, NUL, space, `é`) |
| Rewrite on 4095-byte paths in a 64 KiB thread stack, debug build | passes |
| `cargo clippy -p api --all-targets -- -D warnings` (as `just lint`) | clean |
| `cargo tree -p api -e normal` without the feature | 0 `vstd` lines |

## R1. Where the two functions live and how Verus checks them (FR-003, edge case "proof tool cannot check the `api` crate")

- **Decision**: keep `unreadable` and `percent_decode` in `crates/api/src/static_files.rs`.
  Give `api` the same setup as `domain` (002 research R1): optional `vstd`, a `verus` feature,
  and `[package.metadata.verus] verify = true`. The `api` feature `verus` also turns on
  `domain/verus`. One call checks both crates: `cargo verus focus -F verus -p domain -p api`.
- **Rationale**:
  - Constitution XI (v3.11.0) names "a pure function in `api` … that the feature's plan names
    for proof". The plan names them here (see plan Summary).
  - Spike: Verus accepts the `api` crate with its `async` middleware, `axum`, and `sqlx`.
    Items without `verus_verify` are not checked: Verus reports "ignored because it is either
    declared outside the verus! macro or it is marked as `external`" only when proved code
    calls them.
  - Spike: without `domain/verus`, Verus compiles `domain` with `cfg(verus_only)` but without
    `vstd` and stops with 60 errors (`cannot find attribute verus_verify`).
  - Spike: `focus -p api` checks only `api` items (14), so `domain` is not checked twice.
  - `sqlx` macros build offline from `crates/repository/.sqlx` (no `DATABASE_URL` in the spike).
- **Alternatives considered**:
  - Move the functions into `domain`: Principle IV defines `domain` as entities, value objects,
    and ports; request paths are HTTP-adapter concerns. Rejected
  - A new crate for the two functions: one crate per backend layer (Principle IV) and no need
    (Verus checks `api` as it is). Rejected
  - A proof crate with a copy of the functions: proves a copy, not the shipped code (002 R1).
    Rejected

## R2. Rewrite for Verus (FR-001, FR-002, FR-004)

- **Decision**: rewrite both functions over bytes, with the same results:
  - `percent_decode(segment: &[u8]) -> Vec<u8>`: one `while` loop, as today. The escape value
    comes from a new `escape_value(first, second) -> Option<u8>` (two hex digits, or `+` and
    one hex digit) built on `hex_digit(byte) -> Option<u8>`
  - `unreadable(path: &str) -> bool`: length check, then one loop over segments with
    `segment_end(path, start)` (first `/` at or after `start`) and `contains_zero(bytes)`
  - Radix 16 and the letter offset 10 become named constants (Principle IX)
- **Rationale**: vstd `0.0.0-2026-11-29-0413` specifies `str::as_bytes`, `str::len`, slice
  index and `get`, `Vec::with_capacity`, `Vec::push`, `Vec::len` (`string.rs`,
  `std_specs/slice.rs`, `std_specs/vec.rs`). It has no specification for `str::split`,
  `std::str::from_utf8`, `u8::from_str_radix`, `Iterator::any`, or `<[T]>::contains` (search
  of the vstd source). Proved code cannot call a function without a specification.
- **Equal behavior**: the spike compared the rewrite with the old code on every byte pair and
  on 579,194 strings (table above): no difference. The kept test
  `escape_value_matches_from_str_radix_for_every_byte_pair` pins `escape_value` to the
  standard library for all 65,536 pairs. The example tests (R8) and the 11 tests of
  `crates/api/tests/static_files.rs` guard the rest.
- **Alternatives considered**: keep `from_str_radix` and `from_utf8` and assume their behavior
  in `verus-trusted` (`assume_specification`). Two new trusted facts, one of them the `+` sign
  rule that the spec states; the rewrite needs none. Rejected

## R3. Loops, not recursion (FR-003)

- **Decision**: write the loops as loops, with Verus invariants in attribute style
  (`#[cfg_attr(verus_only, verus_spec(invariant …, decreases …))]` on the loop). Add
  `#![cfg_attr(verus_only, feature(stmt_expr_attributes, proc_macro_hygiene))]` to
  `crates/api/src/lib.rs`. Proof hints go in `#[cfg(verus_only)] proof! { … }` statements.
- **Rationale**:
  - 002 used recursion (`TaskList::first_stored_fault`) because "`cfg_attr` on a statement is
    unstable (`macro attributes on expressions`)" (002 tasks.md, T-notes of `restore`). The
    spike reproduced that error, then removed it with the crate attribute above, which only
    the Verus run sees (`cfg(verus_only)`). Plain `cargo build` and Clippy strip the
    `cfg_attr` and pass.
  - The spike's recursive form needed 1–2 MiB of stack in a debug build and 256–512 KiB in a
    release build for a 4095-byte path (it overflowed at 1 MiB debug and 256 KiB release).
    Tokio worker threads and Rust test threads default to 2 MiB
    (https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html#method.thread_stack_size,
    https://doc.rust-lang.org/std/thread/#stack-size). A stack overflow aborts the process.
    The loop form passes in a 64 KiB stack.
  - `#[cfg]` on a statement is stable Rust, so `proof!` blocks vanish from every build that
    ships (spike: plain build passes).
- **Alternatives considered**: recursion as in 002 (abort risk above); `verus!` around product
  code (every build would depend on the Verus macros, 002 R1). Rejected

## R4. Proof statements (FR-001, FR-002, Principle IX)

- **Decision**: one `#[cfg(verus_only)] verus! { … }` block at the end of `static_files.rs`
  holds the spec side (catalog in [data-model.md](data-model.md#spec-functions)):
  - Spec constants `SPEC_MAX_SEGMENT_BYTES = 255` and `SPEC_MAX_PATH_BYTES = 4096`, each with a
    comment naming 005 FR-002 (002 R5: a second statement of the value, so a changed product
    constant fails the proof)
  - `spec_decode_from(s, i)`: FR-001 as written, left to right from index `i`
  - `is_segment(p, a, b)`: the spec's **Segment** definition (bounded by the path ends or `/`,
    no `/` inside, empty segments count)
  - `spec_unreadable(p)`: FR-002 as written
- **Rationale**: the statements follow the spec words, not the code: the readability rule
  quantifies over all segments (`exists a, b`), not over the loop. The spike proved the loop
  against that quantifier with two proof hints.
- **Name the requirement**: each `ensures` line ends in `// 005 FR-001` or `// 005 FR-002`, so
  a failure names its requirement (FR-007; 002 contract `just-verify.md`).

## R5. Planted bugs and the runner (FR-006, FR-007, FR-009)

- **Decision**: 5 patches in `proofs/planted/` (list in
  [data-model.md](data-model.md#planted-bugs)), at least one per rule and one per boundary
  (SC-002). The runner changes:
  - **Packages**: new justfile variable `verus_packages := "domain api"`, the one list.
    `verify-proofs` runs `cargo verus focus -F verus` with `-p` for each; `verify-planted`
    passes it to `scripts/check-planted-bugs.sh` as `VERUS_PACKAGES`, which replaces the fixed
    `-p domain`
  - **Free functions**: `function_range` finds `Type::name` methods only (`impl Type`, 4-space
    indent). Add: a header function without `::` matches a top-level `fn name` and runs from
    its doc comment and attributes to the first line `}`
  - **`PROOF_CMD` path** (test hook): the module comes from `crates/<crate>/src/<module>.rs`,
    not only `crates/domain/src/`
- **Rationale**: the spike's 5 bugs were rejected inside their functions:
  `escape_value` (line of its `ensures`), `percent_decode` (loop invariant), `unreadable`
  (its `ensures` or loop invariant). That is the runner's rejection rule (002 R6).
  `unreadable` holds 3 bugs, so the grouped runner needs 3 groups for `api`, as for the 12
  `domain` bugs today; each group checks both crates in one call.
- **Groups keep one crate** (found in tasks T022): a group that mixed `domain` and `api` patches
  read both `api` patches as ACCEPTED; run alone, both were rejected. A Verus error in `domain`
  stops Cargo before it checks `api`, which depends on it. The runner now groups patches of one
  crate only: 6 groups (3 `domain`, 3 `api`), 17 rejected.
- **Test**: `ui/tests/repo/planted-runner.test.ts` gets a test that maps a Verus error to a
  free function (fake output through `VERUS_CMD`), named after US3.5.

## R6. Trusted list (FR-005, SC-005)

- **Decision**: extend `proofs/trusted-list.md` with TL-14 to TL-16
  ([data-model.md](data-model.md#trusted-list-entries)). The requirement column and the
  completeness table's first column become `Requirement`, with the feature number in each
  value (e.g. `001 FR-018`, `005 FR-002`), because entries now trace to two specs. Format:
  [contracts/trusted-list.md](contracts/trusted-list.md).
- **No new `verus-trusted` fact**: the rewrite calls only functions that vstd specifies (R2).
  Their specifications are vstd's, covered by TL-9 (tool trust).
- **`trusted-list.test.ts`**: reads both rule catalogs (002 and 005 `data-model.md`), requires
  rows for `001 FR-010`, `001 FR-018`, `001 FR-023`, `005 FR-001`, `005 FR-002`, and matches
  the new header.

## R7. Gate 10 in CI (FR-008, SC-001)

- **Decision**: no workflow change. `just verify` stays the one command.
- **Rationale**:
  - The `proofs` filter already matches `crates/**/*.rs` and `**/Cargo.toml`
    (`.github/ci-paths.yml`), so a change in `crates/api` runs gate 10
  - The cache of `target/verus` keys on `Cargo.lock` and the pins; `api` adds its dependencies
    (`axum`, `tokio`, `sqlx`) to that build. Warm: 27.6 s for both crates (spike). Cold time
    in CI: measure in the first run; the job timeout is 15 minutes
- **Measured** (2026-12-08, CI run 47949096349, gate 10 with `api`): 4 min 55 s for the job. The
  Verus cache was restored from a restore key (an older build directory), so this is not a cold
  time; a cold run was not measured.
- **Docs**: `AGENTS.md` gate 10 line and Verus row name `crates/api` too; the Verus upgrade
  line names the `vstd` pin in `crates/api/Cargo.toml` as well.

## R8. Example tests before the rewrite (FR-004, US3.1)

- **Decision**: a `#[cfg(test)] mod tests` in `static_files.rs` (the functions are private),
  one test per case of US1 scenarios 2–5 and US2 scenarios 1–7, named after the scenario
  (constitution III). Written and run against the code at `12d34bb` first; they pass, because
  they pin current behavior (spec Assumptions). Plus
  `escape_value_matches_from_str_radix_for_every_byte_pair`, added with `escape_value`.
- **Test-first for proofs** (constitution III, XI): write the Verus statements on the unchanged
  code first; Verus rejects them (the code calls `str::split` and `u8::from_str_radix`, which
  have no specification). Then rewrite until Verus passes.

## R9. Build output on disk (FR-010, SC-006)

- **Decision**: keep `verus_target_dir := "target/verus"` and the planted worktrees under
  `target/planted/`. No recipe or script of gate 10 uses `/tmp`.
- **Evidence**: `grep -n "tmp\|mktemp\|TMPDIR"` over `scripts/verus-tools.sh`,
  `scripts/check-planted-bugs.sh`, and the gate 10 recipes finds no match.

## R10. Formal model

- **Decision**: no formal model change. The feature changes no domain state, transition, or
  concurrency rule, and no behavior (constitution V; spec Assumptions).
