# Proofs

Verus proves the domain rules in `crates/domain` (constitution XI). This folder holds what the
proofs do not cover and the bugs they must reject.

## Contents

| Path | Holds |
|------|-------|
| `planted/` | One patch per planted bug; each MUST be rejected by the proof check |
| `trusted-list.md` | Everything the proofs assume and do not prove (TL-1 to TL-13), each with its reason and covering tests |

Rule IDs (PR-n) and the planted bug of each rule: `specs/002-proved-domain/data-model.md`.
Allowed reasons for a trusted-list entry: `specs/002-proved-domain/contracts/trusted-list.md`.

## Run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
just verify          # gate 10: verus-tools, verify-proofs, verify-planted
just verify-proofs   # proofs only
just verify-planted  # planted bugs only
just repo-checks     # tests of the runner, the trusted list, and the CI decisions
```

`just verus-tools` downloads the pinned Verus release once and checks its SHA-256 on every run.

## Planted bugs

**Name**: `<scenario>-<rule>-<bug>.patch`, named after the spec scenario it tests
(e.g. `us1_02-change-status-accepts-stale.patch`).

**Header**: the first line is `# <rule id> · <function> · <requirement>: <what the bug does>`.

**Check**: `scripts/check-planted-bugs.sh` applies patches in temporary worktrees under
`target/planted/`. Patches that target different functions share one Verus call. A patch counts as
rejected if Verus reports an error inside its function (from the item's own doc comment and
attributes to the end of the body). Verus runs with `CARGO_TERM_COLOR=never`; color codes are
stripped anyway.

**Failures**:
- `planted <file>: ACCEPTED — the proof of <rule> (<function>) no longer rejects this bug` → the proof got weaker
- `planted <file>: does not apply — update the patch` → the code moved

**Test hooks** (used by `ui/tests/repo/planted-runner.test.ts`): `PLANTED_DIR` (patch folder),
`PLANTED_JOBS` (parallel groups), `PROOF_CMD` (one command per patch, no grouping), `VERUS_CMD`
(replaces `cargo verus` on the grouped path).

## Add a planted bug for a rule

1. Write the proof of the rule first; confirm `just verify-proofs` passes.
2. Change the function so it breaks the rule (e.g. `<` → `<=`); keep the change inside that function.
3. Save it: `git diff -- crates/domain/src/<file>.rs > proofs/planted/<scenario>-<rule>-<bug>.patch`.
4. Add the header line at the top of the patch; revert the change in the working tree.
5. Run `just verify-planted`: the new patch MUST show `rejected`.
6. List the bug in the rule's row in `data-model.md`.

## Add a trusted-list entry

Add a row to `trusted-list.md` with the next free `TL-<n>` (never reuse an ID), an allowed reason,
and covering tests that exist. Add the part to the completeness table. `just repo-checks` verifies
both.
