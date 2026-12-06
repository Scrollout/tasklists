# Contract: UI Planted Bugs

Interface between the planted-bug runner (`scripts/check-planted-bugs.sh`), the UI check
command (`scripts/ui-planted-check.sh`), and the patch files (`ui/tests/planted/*.patch`).
It implements spec FR-014; research R9 and R10 explain the decisions.

## Command

```text
just test-ui-planted
  → PLANTED_DIR=ui/tests/planted PROOF_CMD=scripts/ui-planted-check.sh scripts/check-planted-bugs.sh
```

- `just test` (CI gates 2–3) runs `just test-ui-planted` after `npm test`
- Local and CI runs use the same command (FR-013)

## Patch file

- **Location**: `ui/tests/planted/<id>-<what-breaks>.patch`, e.g.
  `up7-keeps-repeated-list.patch`
- **First line** (header):

  ```text
  # <property id> · <test file> · 003 <requirement>: <what the bug does>
  ```

  e.g. `# UP-7 · your-lists.property.test.ts · 003 FR-006: parse keeps a repeated list`
- `<test file>` is a file name under `ui/tests/`. The runner passes it to the command as the
  first argument.
- **Body**: a `git diff` against `HEAD` that changes exactly one file under `ui/src/`

## `scripts/ui-planted-check.sh <test file> [<module>]`

Runs in the temporary worktree that the runner created and patched. `<module>` is ignored: the
runner derives it from `crates/domain` paths only.

1. Copy `<main repo>/ui/node_modules` into `ui/node_modules` of the worktree with
   `cp -a --reflink=auto`, unless it is already there. A symlink does not work: Vitest failed
   with `Cannot find module '/@fs/…/@testing-library/svelte/src/vitest.js'` (tasks.md T006).
   The copy takes about 4.3 s for 488 MB, once per worktree.
2. Copy `<main repo>/ui/src/lib/generated/` and `<main repo>/ui/src/lib/paraglide/` into the
   worktree. Both are gitignored and come from `npm run generate`.
3. Run `npx vitest run tests/<test file> --reporter=json --outputFile=<scratch>/result.json` in
   `ui/`.
4. Exit with:

| Exit | Meaning | When |
|------|---------|------|
| 1 | Bug rejected (good) | At least one test failed: an assertion, or an error thrown inside a test |
| 0 | Bug accepted (gate fails) | Every test passed |
| 2 | Check could not run (gate fails) | No test ran, a file failed to load, or the setup failed |

The first line of output names the failing test on exit 1; the runner prints it as the reason.

## Runner output (unchanged format, neutral wording)

```text
planted up7-keeps-repeated-list.patch: rejected (us2_01 any stored text …)
planted up7-keeps-repeated-list.patch: ACCEPTED — the check of UP-7 (your-lists.property.test.ts) no longer rejects this bug
planted up7-keeps-repeated-list.patch: does not apply — update the patch
planted up7-keeps-repeated-list.patch: the check did not run (exit 2): …
```

The runner exits non-zero if any patch is accepted, does not apply, or could not be checked.

## Repo checks (`ui/tests/repo/`)

- `planted-runner.test.ts` keeps passing with the neutral wording
- New `property-tests.test.ts`:
  - every `ui/tests/planted/*.patch` has a valid header naming an existing test file
  - `fast-check` is a devDependency only
  - no file under `ui/src/` imports `fast-check`
- New `ui-planted-check.test.ts` (us1_13):
  - with a probe patch and a probe test that the patch breaks → exit 1
  - with a patch the test does not notice → exit 0
  - with a missing test file → exit 2
