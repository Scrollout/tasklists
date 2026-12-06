# Implementation Plan: UI Property-Based Tests

**Branch**: `003-ui-property-tests` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/003-ui-property-tests/spec.md`

## Summary

Add generated-input tests to the UI (constitution v3.8.0 Principle III) with `fast-check` as the
only new dependency (research R1).

**Test levels**
- **Properties**: failed-save messages through the real client code (P1) and remembered lists
  (P2).
- **Scheduler tests** (`fc.scheduler`): out-of-order responses on the list page (P3).
- **Model-based tests** (`fc.commands`): `TitleForm` and `TaskItem` (P4).

**Shared rules**
- Every run uses one fixed seed.
- Every generator lives in one module (Principle IX).
- Six planted bugs live in `ui/tests/planted/`. They are re-checked on every run of gates 2–3,
  through the existing planted-bug runner and its `PROOF_CMD` hook (research R9).

**User-visible changes**: only four fixes for responses outside the API contract (C-1 to C-4).
Each starts as a failing example test.

## Technical Context

**Language/Version**: TypeScript 6 (strict), Svelte 5.60, Node ≥ 24.22.1 < 25 (`ui/package.json`
`engines`); Bash for the planted-bug command

**Primary Dependencies**:
- New: `fast-check` `^4.11.0` (MIT; dependency `pure-rand` 8, MIT), devDependency
- Existing: Vitest 4.1.12, jsdom 31, `@testing-library/svelte` 5.4

**Storage**: N/A. Browser storage is simulated with an in-memory `Storage`, as the existing
helpers already do.

**Testing**:
- Vitest (jsdom) for UI tests
- Vitest (node, `vitest.repo.config.ts`) for repo checks
- `scripts/check-planted-bugs.sh` with the new `scripts/ui-planted-check.sh`

**Target Platform**: Linux CI runners (`ubuntu-24.04`) and WSL2 locally. The shipped image is
unchanged apart from C-1 to C-4.

**Project Type**: web service + SPA (existing). This feature adds UI tests and four UI fixes.

**Performance Goals** (SC-004):
- UI test run ≤ 4.2 s + 15 s
- planted re-check ≤ 30 s

**Constraints**:
- fixed seed (Principle III)
- no network in tests (FR-012)
- 0 bytes added to the shipped UI bundle (SC-005)
- no Python (project rule)
- `@typescript-eslint/no-magic-numbers` applies to tests

**Scale/Scope**:
- 14 properties (UP-1 to UP-14)
- 4 example tests (`us1_04`–`us1_07`) and 6 checks (`us1_01` kinds, `us1_08`, `us1_09`, `us1_11`–`us1_13`)
- 6 planted bugs
- 4 product changes
- 8 new test files, 1 generator module, 1 new script

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution v3.8.0. Result before research: **pass with one justified deviation** (Principle I,
see Complexity Tracking). Result after design: **pass**, same deviation.

### Required per-feature confirmations (Development Workflow & Quality Gates)

| Check | Result | Evidence |
|-------|--------|----------|
| P1 is an end-to-end tracer through UI → API → Features → Domain → Repository | Deviation, justified | P1 runs end to end through the test tool chain: dependency, seed, generators, real client code, message, CI gates 1–3, planted re-check. Server layers are unchanged; 001 E2E tests (gate 8) still cover the failure messages through every layer. See Complexity Tracking |
| Every FR, edge case, and P1 fault traces to a test | Pass | Spec checklist maps FR-001–FR-014 to US1–US4 scenarios; [data-model.md](data-model.md) maps each scenario to UP-n or a named example test |
| Layer and crate dependencies follow Principle IV | Pass | No new layer dependency. C-1 to C-4 stay in the UI client and add no business rule: they validate response shapes against the OpenAPI document |
| TLA+ model in `formal/` updated, or "No formal model change" with a reason | Pass | No formal model change: no domain state, transition, or concurrency rule changes |
| Each domain rule is proved (XI), or on the trusted list | Pass | No domain rule changes |
| OpenAPI contract covers every endpoint and error | Pass | No API change; C-4 reads the `Task` schema bounds from it |
| Resource budgets unchanged | Pass | `fast-check` is a devDependency that `ui/src` never imports (checked by `us1_12`); gate 9 still measures the bundle |
| Principle IX for SQL, limits, config, UI text, error IDs | Pass | Limits from `generated/limits.ts`; problem types from `generated/problems.ts`; messages from the catalog; generators in one module (R4) |
| Every artifact produced at image build time | Pass | No build change |

### Principles

| Principle | Result | How this plan complies |
|-----------|--------|------------------------|
| I. Tracer-First | Deviation, justified | See the first row above and Complexity Tracking |
| II. Traceable Requirements | Pass | 14 FRs with scenarios. Each fault on the P1 path has an **If** … **then** FR: invalid response fields (FR-002 to FR-005), failing property (FR-010), planted bug not caught or not applying (FR-014) |
| III. Test-First | Pass | C-1 to C-4 each start as a failing example test (`us1_04`–`us1_07`), then the fix. Each property passes on the clean code, then its planted bug makes it fail (re-checked on every run of gates 2–3). Fixed seed (R2); a shrunk counterexample becomes an example test (FR-011). Tests are named after scenarios (`us1_01`, …) |
| III. UI test level | Pass | Component tests remain. Properties (UP-1–UP-10), model-based tests of the components that send API requests (`TitleForm`, `TaskItem`: UP-13, UP-14), and `fc.scheduler` for out-of-order responses (UP-11, UP-12) |
| IV. Layered Architecture | Pass | UI still calls only the public API |
| V. Formally Verified Domain | Pass | No formal model change |
| VI. Contract-First API | Pass | No contract change; the UI follows it more strictly (C-3, C-4) |
| VII. Resource Efficiency | Pass | 0 bytes shipped (SC-005); test time capped (SC-004) |
| VIII. Container-Native | Pass | No runtime change |
| IX. Single Source of Truth | Pass | One generator module; one planted-bug runner; one seed constant |
| X. Build-Time Compilation | Pass | No change |
| XI. Proved Domain Code | Pass | Not affected. The runner it uses gains a neutral message wording (R9) |
| Tooling parity | Pass | Same `just test` locally and in CI. `just lint` covers the new script (ShellCheck), Knip, and Trivy. `AGENTS.md` gains the planted-UI line |

## Project Structure

### Documentation (this feature)

```text
specs/003-ui-property-tests/
├── plan.md              # This file
├── research.md          # Phase 0: R1–R11
├── data-model.md        # Phase 1: properties, models, generators, planted bugs, product changes
├── quickstart.md        # Phase 1: validation guide
├── contracts/
│   └── ui-planted-bugs.md   # runner, command, patch header, exit codes
├── checklists/
│   └── requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
ui/
├── package.json                     # + fast-check (devDependencies)
├── src/lib/
│   ├── failure.ts                   # C-1, C-2
│   └── api/client.ts                # C-3, C-4
└── tests/
    ├── setup.ts                     # fixed seed; fetch guard (R2, R11)
    ├── arbitraries.ts               # new: every generator, PROPERTY_SEED (R4)
    ├── failure.test.ts              # new: us1_04–us1_07 example tests
    ├── failure.property.test.ts     # new: UP-1–UP-6, us1_08, us1_09, us1_11
    ├── your-lists.property.test.ts  # new: UP-7–UP-10
    ├── ListPage.scheduler.test.ts   # new: UP-11, UP-12
    ├── TitleForm.model.test.ts      # new: UP-13
    ├── TaskItem.model.test.ts       # new: UP-14
    ├── planted/*.patch              # new: PB-1–PB-6
    └── repo/
        ├── property-tests.test.ts   # new: us1_12, patch headers
        └── ui-planted-check.test.ts # new: us1_13
scripts/
├── check-planted-bugs.sh            # neutral wording in two messages (R9)
└── ui-planted-check.sh              # new: PROOF_CMD for UI patches
justfile                             # + test-ui-planted; test calls it
AGENTS.md                            # gates 2–3 line: planted UI bugs; replay note
```

**Structure Decision**: existing layout. Property and model-based tests sit next to the example
tests in `ui/tests/`, one file per story area. Planted UI patches stay under `ui/` so the
`proofs` path filter (gate 10) does not fire for them, while the `code` filter runs gates 2–3.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Principle I: P1 does not run through API → Features → Domain → Repository | The feature adds UI tests and four UI-only fixes; no server layer changes | Making P1 hit the server (e.g. an E2E property against the composed containers) adds gate 8 cost to every run and tests server code that Verus, `proptest`, and Schemathesis already cover. The 001 E2E tests keep covering the failure messages through every layer |
