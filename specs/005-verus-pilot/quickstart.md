# Quickstart: Validate the Verus Pilot for Pure API Code

Feature: [spec.md](spec.md) · Plan: [plan.md](plan.md)

## Prerequisites

```sh
export PATH="$HOME/.cargo/bin:$PATH"
just verus-tools   # pinned Verus release and Rust 1.100.0; cached under .cache/verus/
```

All build output goes to `target/` on disk (FR-010). Do not set `CARGO_TARGET_DIR` to `/tmp`.

## 1. Example tests pin current behavior (US3.1, FR-004)

Run before any proof change, on the code of commit `12d34bb` plus the new tests only:

```sh
cargo test -p api --lib static_files::tests
cargo test -p api --test static_files
```

Expected: every example test of [data-model.md](data-model.md#example-tests) passes; 11 of 11
in `static_files.rs` pass.

## 2. The statements fail on the unchanged code (constitution III, XI)

Add the `verus_spec` statements; keep the old bodies.

```sh
just verify-proofs
```

Expected: errors in `crates/api/src/static_files.rs` (calls without a Verus specification,
e.g. `str::split`, `u8::from_str_radix`). This is the red step.

## 3. The proofs pass (US1.1, US2, SC-001)

After the rewrite:

```sh
just verify-proofs
```

Expected: `domain` then `api`, each `N verified, 0 errors` (41 and 20), then `0 verified, 0 errors`
for the `tasklists` binary of `api` (no proof items).

## 4. Planted bugs are rejected (US1.7, US2.8, US3.5, SC-002)

```sh
just verify-planted
```

Expected: one `rejected` line for each of the 12 `domain` patches and the 5 patches of
[data-model.md](data-model.md#planted-bugs). Exit 0.

Negative check: move one new patch's change into the working tree and run step 3 → Verus fails
and the error line shows `// 005 FR-00x`. Revert the change.

## 5. Behavior unchanged (US3.2, SC-003)

```sh
cargo test -p api --lib static_files::tests
cargo test -p api --test static_files
```

Expected: all pass, including `escape_value_matches_from_str_radix_for_every_byte_pair`.

## 6. No proof code ships (US3.3, SC-004)

```sh
cargo tree -p api -e normal | grep -c vstd    # expected: 0
just env-file && just build   # .env from .env.example if missing
```

## 7. Trusted list and CI checks (US3.4, SC-005)

```sh
just repo-checks
```

Expected: `trusted-list.test.ts`, `planted-runner.test.ts`, and `ci-paths.test.ts` pass.

## 8. Gate 10 in full (US3.6)

```sh
just verify
```

Expected: exit 0. In CI, a pull request that changes `crates/api/**/*.rs` runs gate 10 and
logs the same output to `target/ci/gate-10.log`.
