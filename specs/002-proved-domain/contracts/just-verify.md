# Contract: `just verify` (gate 10)

The one command for the proof check, locally and in CI (FR-012, FR-013). Recipes live in the
`justfile`; pins per [research R7](../research.md#r7-tool-pins-and-installation-constitution-tooling-parity).

## Recipes

| Recipe | Does | Exit |
|--------|------|------|
| `just verus-tools` | Downloads the pinned Verus release zip into `.cache/verus/<version>/` (skips if present), checks its SHA-256, installs the pinned Rust toolchain with `rustup --profile minimal` | 0 when ready; non-zero on download failure or hash mismatch (FR-014) |
| `just verify-proofs` | Runs `cargo verus focus -F verus -p domain` with `RUSTFLAGS=--cap-lints=warn` and `CARGO_TARGET_DIR=target/verus` | 0 only with `N verified, 0 errors`; non-zero otherwise |
| `just verify-planted` | Runs `scripts/check-planted-bugs.sh`: each patch in `proofs/planted/` is applied in a temporary worktree and the proof check MUST fail | 0 only if every patch applies and is rejected; non-zero otherwise |
| `just verify` | `verus-tools`, then `verify-proofs`, then `verify-planted` | 0 only if all three pass |

## Output

- `verify-proofs`: Verus output as is; on failure it names the function and the failed
  `ensures` clause, whose comment names the requirement (FR-007).
- `verify-planted`: one line per patch, e.g.
  `planted change-status-accepts-stale.patch: rejected (postcondition not satisfied)`.
  Failure lines:
  - `planted <file>: ACCEPTED — the proof of <rule> no longer rejects this bug` (FR-017)
  - `planted <file>: does not apply — update the patch` (stale patch)
- Both write the same output in CI, captured to `target/ci/gate-10.log`.

## Guarantees

- No recipe changes tracked files; planted bugs never touch the working tree.
- No recipe needs network access after `verus-tools` has run once.
- Normal builds (`cargo build`, `just build`, the image) never invoke Verus and never cap lints.

## Planted-bug files

- Location: `proofs/planted/<rule>-<bug>.patch`, unified diff against the repository root
  (`git diff` output).
- `<rule>` is the function in kebab case (e.g. `change-status`, `next-position`); `<bug>` says
  what the bug does (e.g. `accepts-stale`).
- First line of the patch: a comment header naming the rule ID and requirement, e.g.
  `# PR-1 · 001 FR-018: accept a change based on a stale version`.
- Each proved rule MUST have at least one file (FR-008).
