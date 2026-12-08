# Contract: `just docs-check`, `just docs-graph`, `just docs-planted`

The commands that check the bundle and make the graph view. Gate 1 runs them through
`just lint`; the pre-commit hook runs `just docs-check` (research R9).

## Justfile pins (one place, Principle IX)

| Variable           | Value                                                                                          | Research |
| ------------------ | ---------------------------------------------------------------------------------------------- | -------- |
| `okf_commit`       | `527e81aff55992be21507e97004286789126f88c`                                                     | R1       |
| `okf_python_image` | `python:3.13-alpine@sha256:758d04216452bb905dc25d2c34792b88c111eb4306b754a4cabb655293fca8a5`   | R5       |
| `okf_pyyaml`       | `pyyaml==6.0.4 --hash=sha256:a56491babf0d976625807953bd192dd9de973fccb3270e77b1a795b152a26175` | R5       |
| `docs_bundle`      | `docs/architecture`                                                                            | R2       |

## Recipes

| Recipe               | Does                                                                                                                                                                                                                                                                                                                                                                                  | Exit                                                                                             |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `just docs-graph`    | Fetch the OKF repository at `okf_commit` into `.cache/okf/<commit>/` once (clone, then check that `HEAD` equals the commit); call `generate_visualization` in `okf_python_image` with only PyYAML installed; write `docs/architecture/viz.html`, and from the fixture `ui/tests/docs/fixtures/lifecycle/` write `target/docs-graph/lifecycle-viz.html`; print concept and edge counts | 0 on success; non-zero if the fetch, the commit check, or the call fails                         |
| `just docs-validate` | `.claude/skills/okf-generate/scripts/validate.py --strict docs/architecture` in `okf_python_image`; output also to `target/docs-check/validate.txt` (read by `us2_01`)                                                                                                                                                                                                                | the validator exit code: 0 conformant, 1 findings, 2 could not run                               |
| `just docs-check`    | 0. delete `target/docs-check/` (no old report remains); 1. `just docs-validate`; 2. `just docs-graph`; 3. `npx vitest run --config vitest.docs.config.ts` (in `ui/`)                                                                                                                                                                                                                  | 0 only if all three pass; the first failure names the file, line, and finding code (e.g. `W115`) |
| `just docs-planted`  | `scripts/check-planted-bugs.sh` with `PLANTED_DIR=tests/docs-planted`, `PROOF_CMD=scripts/docs-planted-check.sh`                                                                                                                                                                                                                                                                      | 0 only if every patch is rejected                                                                |

## `scripts/docs-planted-check.sh`

Called by the planted-bug runner in a worktree that holds one patch. Arguments are ignored
(the patch header names the fault, not a function).

| Exit | Meaning                                                                                   |
| ---- | ----------------------------------------------------------------------------------------- |
| 1    | caught: `just docs-check` failed with a finding (validator exit 1, or a Vitest assertion) |
| 0    | missed: `just docs-check` passed                                                          |
| 2    | could not run: validator exit 2, Docker or fetch failure, Vitest load error               |

Like `scripts/ui-planted-check.sh`, it copies `ui/node_modules` into a linked worktree once.
Vitest exits 1 both for a failed assertion and for a load error, so the script runs it with
`--reporter=json --outputFile=target/docs-check/vitest.json`: failed tests > 0 → 1; a failed
run with 0 failed tests → 2.

## Planted patches (`tests/docs-planted/`)

Header line: `# <id> · docs · <scenario>, <requirement>: <what the fault does>` (e.g. `US4 #1, FR-019`).

| File                      | Fault                                                           | Expected finding                          |
| ------------------------- | --------------------------------------------------------------- | ----------------------------------------- |
| `d1-broken-link.patch`    | a concept links to a concept file that does not exist           | `validate.py` W115                        |
| `d2-missing-source.patch` | a source `resource` names a repository path that does not exist | `ui/tests/docs/architecture-docs.test.ts` |
| `d3-no-type.patch`        | a concept loses its `type`                                      | `validate.py` W120                        |

## CI (gate 1)

After `just lint`, the `lint` job uploads `docs/architecture/viz.html` as the artifact
`architecture-graph`, with the `actions/upload-artifact` pin `ci.yml` already uses.

## Build output

- `.cache/okf/` (gitignored): the fetched OKF repository; `target/planted/`: worktrees of the
  planted runner. No recipe writes to `/tmp` on the host.
