# Contract: `just verify` (gate 10)

The one command for the proof check, locally and in CI (FR-012, FR-013). Recipes live in the
`justfile`; pins per [research R7](../research.md#r7-tool-pins-and-installation-constitution-tooling-parity).

## Recipes

| Recipe | Does | Exit |
|--------|------|------|
| `just verus-tools` | Runs `scripts/verus-tools.sh` with the pins: downloads the Verus release zip into `VERUS_CACHE_DIR` (default `.cache/verus/<version>/`; skips the download if the zip is present), checks the cached zip's SHA-256 on every run, installs the pinned Rust toolchain with `rustup --profile minimal` | 0 when ready; non-zero on download failure or hash mismatch (FR-014) |
| `just verify-proofs` | Runs `cargo verus focus -F verus -p domain` with `RUSTFLAGS=--cap-lints=warn` and `CARGO_TARGET_DIR` from the `verus_target_dir` pin (`target/verus`, defined once) | 0 only with `N verified, 0 errors`; non-zero otherwise |
| `just verify-planted` | Runs `scripts/check-planted-bugs.sh`: each patch in `proofs/planted/` is applied in a temporary worktree and the proof check MUST fail | 0 only if every patch applies and is rejected; non-zero otherwise |
| `just verify` | `verus-tools`, then `verify-proofs`, then `verify-planted` | 0 only if all three pass |

## Output

- `verify-proofs`: Verus output as is; on failure it names the function and the failed
  `ensures` clause; the first line of each clause ends in a `// FR-xxx` comment, so the
  printed span names the requirement (FR-007).
- `verify-planted`: one line per patch, e.g.
  `planted us1_02-change-status-accepts-stale.patch: rejected (postcondition not satisfied)`.
  Failure lines:
  - `planted <file>: ACCEPTED — the proof of <rule> no longer rejects this bug` (FR-017)
  - `planted <file>: does not apply — update the patch` (FR-019)
- Both write the same output in CI, captured to `target/ci/gate-10.log`.

## Guarantees

- No recipe changes tracked files; planted bugs never touch the working tree.
- No recipe needs network access after `verus-tools` has run once.
- `scripts/verus-tools.sh` reads `VERUS_URL` and `VERUS_CACHE_DIR` (defaults: the pinned release
  asset, `.cache/verus/<version>/`), so `ui/tests/repo/verus-tools.test.ts` checks both failure
  exits offline (spec US1 #10).
- `scripts/check-planted-bugs.sh` reads `PLANTED_DIR` and `PROOF_CMD` (defaults:
  `proofs/planted/`, the proof check on the patch's function); `PROOF_CMD` gets the function name
  (e.g. `Task::change_status`) as its first argument, so `ui/tests/repo/planted-runner.test.ts`
  checks both failure lines offline (spec US1 #7).
- Normal builds (`cargo build`, `just build`, the image) never invoke Verus and never cap lints.

## Planted-bug files

- Location: `proofs/planted/<scenario>-<rule>-<bug>.patch` (data-model.md `Planted bug.name`),
  unified diff against the repository root (`git diff` output).
- `<scenario>` is the spec scenario the bug tests, e.g. `us1_02` (constitution III: checks are
  named after scenarios); `<rule>` is the function in kebab case (e.g. `change-status`,
  `next-position`); `<bug>` says what the bug does (e.g. `accepts-stale`).
- First line of the patch: a comment header naming the rule ID, the function the runner checks,
  and the requirement, e.g.
  `# PR-1 · Task::change_status · 001 FR-018: accept a change based on a stale version`.
- Each proved rule MUST have at least one file (FR-008).
