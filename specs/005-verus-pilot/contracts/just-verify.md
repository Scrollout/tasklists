# Contract: `just verify` (gate 10), extended to `crates/api`

Base contract: `specs/002-proved-domain/contracts/just-verify.md`. This file lists only the
changes (research R1, R5). Everything not named here stays as in 002.

## Recipes

| Recipe | Change |
|--------|--------|
| `just verify-proofs` | Runs `cargo verus focus -F verus` with one `-p <crate>` per entry of the new justfile variable `verus_packages` (`domain api`). Exit 0 only if every crate reports `N verified, 0 errors` |
| `just verify-planted` | Passes `verus_packages` to `scripts/check-planted-bugs.sh` as `VERUS_PACKAGES` |
| `just verify` | Unchanged: `verus-tools`, `verify-proofs`, `verify-planted` |

## `scripts/check-planted-bugs.sh`

| Input | Change |
|-------|--------|
| `VERUS_PACKAGES` (new, required on the Verus path) | Space-separated crates for the Verus call; replaces the fixed `-p domain`. Missing → exit with `VERUS_PACKAGES is not set (the justfile passes verus_packages)` |
| Header function | `Type::name` (method, as today) or `name` (new: a top-level function). The range of a top-level function runs from its first doc comment or attribute line to the first line that is `}` |
| `PROOF_CMD` module argument | Taken from `crates/<crate>/src/<module>.rs` for any crate |
| Groups | Patches of one crate only. A Verus error in one crate stops Cargo before it checks the crates that depend on it, so an `api` patch grouped with a `domain` patch read as ACCEPTED (tasks T022) |

Output lines and exit codes stay as in 002.

## Build output

- Verus: `CARGO_TARGET_DIR=target/verus` (`verus_target_dir`); planted runs:
  `target/verus/planted-<slot>`; worktrees: `target/planted/` (FR-010)
- No recipe or script of gate 10 writes to `/tmp`

## Planted-bug files of this feature

[data-model.md](../data-model.md#planted-bugs). Header example:
`# PR-10 · unreadable · 005 FR-002: a segment of exactly 255 decoded bytes is unreadable`.
