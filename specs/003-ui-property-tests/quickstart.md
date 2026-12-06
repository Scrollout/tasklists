# Quickstart: UI Property-Based Tests

Validation guide for `003-ui-property-tests`. It shows each story working end to end.
Details: [data-model.md](data-model.md) (properties, models, planted bugs) and
[contracts/ui-planted-bugs.md](contracts/ui-planted-bugs.md).

## Prerequisites

- Node per `ui/package.json` `engines`; `npm ci` and `npm run generate` in `ui/`
- `$HOME/.cargo/bin` on `PATH` for `just`

## 1. All tests pass, twice, with the same inputs (US1 #8, SC-003)

```bash
cd ui && npx vitest run && npx vitest run
```

Expect: both runs pass with the same test count. `us1_08` confirms the fixed seed.

## 2. Failed saves always show a catalog message (US1, P1)

```bash
cd ui && npx vitest run tests/failure.property.test.ts tests/failure.test.ts
```

Expect: UP-1 to UP-6 pass, and the example tests `us1_04` to `us1_07` pass.

To see a failure report: temporarily make `writeFailureMessage` return `''` for `list-full`
(PB-1). Expect:
- the run fails
- the error names `seed`, `path`, and a counterexample with slug `list-full`
- a second run prints the same counterexample (US1 #9)

Revert the change.

## 3. Remembered lists, late responses, forms (US2–US4)

```bash
cd ui && npx vitest run tests/your-lists.property.test.ts tests/ListPage.scheduler.test.ts \
  tests/TitleForm.model.test.ts tests/TaskItem.model.test.ts
```

Expect: UP-7 to UP-14 pass.

## 4. Planted bugs are caught (US1 #13, SC-002)

```bash
just test-ui-planted
```

Expect: one `rejected (…)` line for each of PB-1 to PB-6, and exit 0.

To check the gate fails: weaken a test locally, e.g. remove the uniqueness assertion of UP-7.
Expect `ACCEPTED — the check of UP-7 …` and a non-zero exit. Revert the change.

## 5. Gate parity, guards, and time (US1 #11–12, SC-004, SC-005)

```bash
just lint            # gate 1: Knip, Trivy (fast-check and pure-rand are MIT), repo checks
just test            # gates 2–3: ends with npm test and just test-ui-planted
```

Expect:
- both pass
- `npx vitest run` takes at most 19.2 s (4.2 s baseline + 15 s)
- `just test-ui-planted` takes at most 30 s
- `grep -r "fast-check" ui/src` finds nothing

## 6. List users see no change outside C-1 to C-4 (SC-005)

```bash
just build && just e2e
```

Expect: the feature 001 end-to-end suite passes unchanged.
