# Implementation Plan: Verus Pilot for Pure API Code

**Branch**: `005-verus-pilot` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/005-verus-pilot/spec.md`

## Summary

Prove the decode rule (005 FR-001) and the readability rule (005 FR-002) of the static-file
path check with Verus, under constitution XI. **Functions named for proof** (XI, pure `api`
functions): `unreadable` and `percent_decode` in `crates/api/src/static_files.rs`, with their new
helpers `escape_value`, `hex_digit`, `segment_end`, and `contains_zero`.

Approach, from a spike on 2026-12-07 ([research.md](research.md)):

- The functions stay in `api`. `api` gets the `domain` Verus setup (optional `vstd`, `verus`
  feature that also turns on `domain/verus`). One call checks both crates (R1)
- The bodies are rewritten over bytes, because vstd has no specification for `str::split`,
  `from_utf8`, `u8::from_str_radix`, or `Iterator::any` (R2). The rewrite matched the old code
  on 65,536 byte pairs and 579,194 strings, and passed the 11 existing tests
- Loops stay loops: a crate attribute seen only by Verus allows loop invariants. The recursive
  form of 002 needed up to 2 MiB of stack for a 4095-byte path (R3)
- Gate 10 checks the API proofs and 5 new planted bugs; the runner learns top-level
  functions and a package list (R5). Three trusted-list entries cover the middleware and the
  file system (R6)

Spike result: `14 verified, 0 errors` for `api`; 5 of 5 planted bugs rejected. Behavior stays
as at commit `12d34bb`.

## Technical Context

**Language/Version**: Rust 1.100.1 (product, `rust-toolchain.toml`); Rust 1.100.0 for the
Verus check only (`justfile` `verus_rust_toolchain`)

**Primary Dependencies**: Verus `0.2026.11.29.f823b28`; `vstd =0.0.0-2026-11-29-0413`, new
optional dependency of `api` behind the `verus` feature; `axum`, `tower-http`, `tokio` unchanged

**Storage**: N/A (no schema or query change)

**Testing**: `cargo test` unit tests in `static_files.rs` (example tests, R8); the 11 tests of
`crates/api/tests/static_files.rs`; `cargo verus` proofs; planted-bug patches; Vitest repo
checks in `ui/tests/repo/`

**Target Platform**: Linux CI runners (`ubuntu-24.04`) and WSL2; the shipped image is unchanged

**Project Type**: web service + SPA (existing); this feature adds proofs of two API functions

**Performance Goals**: gate 10 warm ≤ 2 min, as in 002 SC-005 (spike: proofs of both crates
27.6 s warm); no runtime change (loops of the same shape, no allocation added)

**Constraints**: no behavior change (FR-003, FR-004); no proof code in shipped builds
(XI); `forbid(unsafe_code)` kept; build output on disk under `target/`, never `/tmp`
(FR-010); constant stack use for any path (R3); no Python (project rule)

**Scale/Scope**: 2 rules (PR-9, PR-10) over 6 functions, 5 planted bugs, 3 trusted-list
entries, 11 example-test scenarios ([data-model.md](data-model.md))

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution v3.11.0. Result before research: **pass**. Result after design: **pass**.

### Required per-feature confirmations (Development Workflow & Quality Gates)

| Check | Result | Evidence |
|-------|--------|----------|
| P1 is an end-to-end tracer through UI → API → Features → Domain → Repository | Pass, note | No user-facing path changes. As in 002, the P1 story runs end to end through the proof tooling: statement → `just verify` locally → gate 10 in CI → merge blocked on failure (US1.1, US1.7). The static-file path it proves serves the UI on every request |
| Every FR, edge case, and P1 fault traces to a test | Pass | Spec maps FR-001–FR-010 to scenarios; each edge case cites an FR. Example tests per case, proofs, planted bugs, trusted-list checks: [data-model.md](data-model.md) |
| Layer and crate dependencies follow Principle IV | Pass | `api` gains only optional `vstd`. `scripts/check-layers.sh` allows it: only `domain` and `api` may depend on `vstd`, optionally; only `domain` on `verus-trusted` |
| TLA+ model updated, or "No formal model change" with a reason | Pass | No formal model change: no domain state, transition, or concurrency rule changes (R10) |
| Each rule under Principle XI is proved, or on the trusted list | Pass | PR-9, PR-10 proved; middleware and file system on the trusted list, TL-14–TL-16 |
| OpenAPI contract covers every endpoint and error | Pass | No API change |
| Resource budgets unchanged | Pass | No budget change; gate 9 measures as usual |
| Principle IX for SQL, limits, config, UI text, error IDs | Pass | Spec constants named once in the `verus!` block of `static_files.rs` (R4); radix and letter offset named in exec code (R2); package list once in the justfile (R5) |
| Every artifact produced at image build time | Pass | Image build unchanged; Verus never runs in it |

### Principles

| Principle | Result | How this plan complies |
|-----------|--------|------------------------|
| I. Tracer-First | Pass | P1 (decode proof) runs through statement, local gate, CI gate; P2 and P3 extend the same files and gate |
| II. Traceable Requirements | Pass | 10 FRs with scenarios; faults on the P1 path have **If** … **then** FRs: proof fails (FR-007), planted bug accepted or stale (FR-009) |
| III. Test-First | Pass | Example tests first, on the unchanged code (they pin behavior, spec Assumptions); then Verus statements, which fail on the old bodies; then the rewrite (R8). Repo checks: new or changed Vitest tests before the runner and trusted-list changes |
| IV. Layered Architecture | Pass | The functions stay in the HTTP adapter; no business rule moves (R1) |
| V. Formally Verified Domain | Pass | No formal model change (R10) |
| VI. Contract-First API | Pass | No change |
| VII. Resource Efficiency | Pass | Same work per request; loops keep stack use constant (R3) |
| VIII. Container-Native | Pass | No runtime change |
| IX. Single Source of Truth | Pass | See confirmation row above |
| X. Build-Time Compilation | Pass | `cfg(verus_only)` never set in builds; no generated code |
| XI. Proved Domain Code | Pass | Functions named above carry `verus_spec` statements with `// 005 FR-00x`; each rule rejects planted bugs; trusted list names the rest; no new std fact (R6); proof code behind the `verus` feature and `cfg(verus_only)` |
| Standards: `forbid(unsafe_code)` | Pass | Kept in `api`; only the Verus run caps lints (002 R2). The `feature(...)` crate attribute applies under `cfg(verus_only)` only (R3) |
| Tooling parity | Pass | `just verify` in CI and locally; `AGENTS.md` names `crates/api` for gate 10 and the `vstd` pin |

## Project Structure

### Documentation (this feature)

```text
specs/005-verus-pilot/
├── plan.md              # This file
├── research.md          # Phase 0: R1–R10, spike evidence
├── data-model.md        # Phase 1: rules, spec functions, planted bugs, trusted list, example tests
├── quickstart.md        # Phase 1: validation guide
├── contracts/
│   ├── just-verify.md   # gate 10 changes (package list, free functions)
│   └── trusted-list.md  # trusted-list format changes
├── checklists/
│   └── requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
crates/api/
├── Cargo.toml                 # optional vstd; feature verus = [dep:vstd, domain/verus]; metadata.verus
└── src/
    ├── lib.rs                 # cfg_attr(verus_only, feature(stmt_expr_attributes, proc_macro_hygiene)); vstd prelude
    └── static_files.rs        # rewrite, verus_spec statements, verus! spec block, example tests
proofs/
├── planted/                   # + 5 patches (data-model.md)
├── trusted-list.md            # + TL-14–TL-16; Requirement column
└── README.md                  # names crates/api; top-level functions in patch headers
scripts/
├── check-planted-bugs.sh      # VERUS_PACKAGES; top-level function ranges; any crate for PROOF_CMD
└── check-layers.sh            # api may depend on vstd, optionally
ui/tests/repo/
├── planted-runner.test.ts     # + top-level function case (US3.5)
└── trusted-list.test.ts       # Requirement column; 005 FRs; second rule catalog
justfile                       # verus_packages; verify-proofs and verify-planted use it
AGENTS.md                      # gate 10 and Verus rows name crates/api; vstd pin in two Cargo.toml files
Cargo.lock                     # vstd entry for api
```

**Structure Decision**: existing workspace. The proofs sit next to the code they prove, as in
002. Planted bugs and trusted-list entries join the shared `proofs/` folder. No new crate, no
CI workflow change (the `proofs` path filter already covers `crates/api`).

## Implementation Order

1. Example tests in `static_files.rs` on the unchanged code; they pass (FR-004)
2. Repo-check tests first: `planted-runner.test.ts` (top-level function), `trusted-list.test.ts`
   (new column and FRs); then `check-planted-bugs.sh`, `verus_packages`, `check-layers.sh`
3. P1: `api` Verus setup; PR-9 statements (fail on the old body); rewrite of
   `percent_decode` with `escape_value` and `hex_digit`; equivalence test; 2 planted bugs
4. P2: PR-10 statements (fail); rewrite of `unreadable` with `segment_end` and
   `contains_zero`; 3 planted bugs
5. P3: trusted list TL-14–TL-16 and completeness rows; `proofs/README.md`; `AGENTS.md`
6. Full `just verify`, `just lint`, `just test`; CI run on the pull request (cold gate 10 time)

## Complexity Tracking

No violations to justify.
