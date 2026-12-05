# Implementation Plan: Proved Domain Rules

**Branch**: `002-proved-domain` | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-proved-domain/spec.md`

## Summary

Prove the domain rules behind 001 FR-010, FR-018, and FR-023 with Verus (constitution XI),
re-check a planted bug per rule on every relevant CI run, and list what stays unproved with
the tests that cover it. First target: the stale-change decision. Real status changes stop
deciding "stale" in SQL; the repository locks the task, the proved `Task::change_status`
decides, then the repository writes (research R3). New gate 10 (`just verify`) runs through
the path filter; gate 4 (TLC) runs only when the formal model, CI configuration, or justfile
changes. List users see no change.

## Technical Context

**Language/Version**: Rust 1.100.1 (product, `rust-toolchain.toml`); Rust 1.100.0 for the
Verus check only (research R7)

**Primary Dependencies**: Verus release `0.2026.11.29.f823b28`; `vstd =0.0.0-2026-11-29-0413`
(optional, `verus` feature); new crate `verus-trusted`; existing axum, sqlx, tokio unchanged

**Storage**: PostgreSQL 18, no schema change; 1 new query (`lock_task_for_status.sql`),
1 rewritten (`update_task_status.sql`)

**Testing**: existing nextest, proptest, testcontainers, Playwright suites as the safety net;
`cargo verus` for proofs; planted-bug patches (research R6)

**Target Platform**: Linux CI runners (`ubuntu-24.04`) and WSL2 for local runs; the shipped
image is unchanged

**Project Type**: web service + SPA (existing); this feature adds verification tooling

**Performance Goals**: gate 10 ≤ 3 min cold, ≤ 2 min warm; push-to-required-check +≤ 2 min
(SC-005)

**Constraints**: 001 latency budget p95 ≤ 25 ms with one extra statement per status change;
`forbid(unsafe_code)` kept in every crate; no proof code in shipped builds (FR-011); no
Python (project rule)

**Scale/Scope**: 8 proved rules, 13 planted bugs, 9 trusted-list entries
([data-model.md](data-model.md)); 1 repository path rewritten

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution v3.4.0. Result before research: **pass**. Result after design: **pass**.
One note: see Principle V.

### Required per-feature confirmations (Development Workflow & Quality Gates)

| Check | Result | Evidence |
|-------|--------|----------|
| P1 is an end-to-end tracer through UI → API → Features → Domain → Repository | Pass | US1: status click → `PUT …/status` → `set_task_status` → proved `Task::change_status` → locked read and write in PostgreSQL → `412` and notice ([data-model.md](data-model.md#decision-flow-of-a-real-status-change-fr-006)) |
| Every FR, edge case, and P1 fault traces to a test | Pass | Spec checklist maps FR-001–FR-018 to scenarios; proofs, planted bugs, and trusted-list tests in [data-model.md](data-model.md); [quickstart.md](quickstart.md) |
| Layer and crate dependencies follow Principle IV | Pass | `domain` gains only optional `vstd` and `verus-trusted` (no I/O); `verus-trusted` depends on `vstd` only; `scripts/check-layers.sh` gains a rule: no crate depends on `verus-trusted` or `vstd` except optionally `domain` |
| TLA+ model present, or "No formal model needed" | Pass | No new model needed: domain state and transitions are unchanged. 001 `Mark` states an atomic check-and-set; the locked transaction implements it (research R3) |
| Each domain rule is proved (XI), or on the trusted list | Pass | 8 rules PR-1–PR-8; 9 entries TL-1–TL-9 ([data-model.md](data-model.md)) |
| OpenAPI contract covers every endpoint and error | Pass | No API change |
| Resource budgets unchanged | Pass | No budget change; gate 9 measures the extra lock read |
| Principle IX for SQL, limits, config, UI text, error IDs | Pass | New SQL in `crates/repository/queries/`; spec constants named once in `domain::verus_specs` (research R5); tool pins in the justfile only |
| Every artifact produced at image build time | Pass | Image build unchanged; Verus never runs in it |

### Principles

| Principle | Result | How this plan complies |
|-----------|--------|------------------------|
| I. Tracer-First | Pass | P1 (stale change) runs through every layer; P2–P4 extend the same crates, gate, and filter |
| II. Traceable Requirements | Pass | 18 FRs with scenarios; faults (proof fails, planted bug passes, tool missing, stale patch) each have an **If** … **then** FR or a contract rule |
| III. Test-First | Pass | Each statement first, with Verus failing against a stub body, then the real body (XI). Repository rewrite: existing `status_cas.rs` and `us2_04`/`us2_05` tests stay green before and after; the new lock query gets a query-plan test first |
| IV. Layered Architecture | Pass | Decision moves from SQL into `domain`; `repository` keeps storage only |
| V. Formally Verified Domain | Pass, note | Model unchanged and still valid. Gate 4 now runs through the `formal` path filter on pull requests (research R9); pushes to main run it as before. Spec FR-015/SC-006 read as pull requests: flagged for `/speckit-analyze` |
| VI. Contract-First API | Pass | No change; `412`/`428` semantics unchanged |
| VII. Resource Efficiency | Pass | Success path: 2 statements instead of 1; stale path: 1 instead of 2; row lock held for one short transaction |
| VIII. Container-Native | Pass | No runtime change |
| IX. Single Source of Truth | Pass | Spec constants once (R5); SQL in query files; one trusted list; one planted-bug folder; pins once in the justfile |
| X. Build-Time Compilation | Pass | `cfg(verus_only)` never set in builds; `.sqlx/` regenerated for the new query |
| XI. Proved Domain Code | Pass | Rules PR-1–PR-8 with FR comments; 13 planted bugs re-checked by gate 10; trusted list with tests; facts in `verus-trusted`; proof code vanishes from shipped builds (R1) |
| Standards: `forbid(unsafe_code)` | Pass | Kept everywhere; only `just verify` caps lints (R2) |
| Tooling parity | Pass | `just verify` in CI and locally; pins in the justfile; `AGENTS.md` gains the Verus rows |

## Project Structure

### Documentation (this feature)

```text
specs/002-proved-domain/
├── plan.md              # This file
├── research.md          # Phase 0: R1–R11
├── data-model.md        # Phase 1: proved rules, decision flow, trusted list
├── quickstart.md        # Phase 1: validation guide
├── contracts/
│   ├── just-verify.md   # gate 10 command and planted-bug files
│   └── trusted-list.md  # trusted-list format and check
├── checklists/
│   └── requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml                         # member verus-trusted; check-cfg for verus_only
crates/
├── domain/
│   ├── Cargo.toml                 # optional vstd, verus-trusted; feature verus
│   └── src/
│       ├── lib.rs                 # cfg(verus_only) imports
│       ├── task.rs                # PR-1–PR-4 statements
│       ├── task_list.rs           # PR-5–PR-8 statements
│       └── verus_specs.rs         # cfg(verus_only): spec constants, type specs (new)
├── verus-trusted/                 # assumed std facts (new; from the trial)
├── features/                      # unchanged (no pure decision function)
└── repository/
    ├── queries/
    │   ├── lock_task_for_status.sql   # new: SELECT … FOR UPDATE
    │   └── update_task_status.sql     # rewritten: no version predicate
    ├── src/pg_task_list_repository.rs # lock → change_status → write
    └── tests/query_plans.rs           # plan test for the new query
proofs/
├── planted/*.patch                # 13 planted bugs (new)
└── trusted-list.md                # TL-1–TL-9 (new)
scripts/
├── check-planted-bugs.sh          # new; ShellCheck-clean
├── check-trusted-list.sh          # new; runs in just lint
└── check-layers.sh                # + verus-trusted/vstd rule
justfile                           # pins; verus-tools, verify, verify-proofs, verify-planted
.github/
├── ci-paths.yml                   # + proofs, formal filters
└── workflows/ci.yml               # + verify job (gate 10); tlc condition; ci-ok needs
AGENTS.md                          # gate 10, Verus rows, upgrade note
.sqlx/                             # regenerated
```

**Structure Decision**: existing workspace. Proof annotations stay in `crates/domain` next to
the code they prove. Planted bugs and the trusted list get a top-level `proofs/` folder so
later features add to them. The trial worktree is the starting point for `verus-trusted` and
the PR-2, PR-4–PR-6 annotations.

## Implementation Order

1. Tooling: pins, `verus-tools`, `verify-proofs`, `verus-trusted`, `domain::verus_specs`
   (gate runs green with zero rules)
2. P1: PR-1 statement first (fails), then `change_status` body; PR-2, PR-3; planted bugs;
   repository rewrite (R3) under the existing tests
3. P2: PR-4–PR-8, planted bugs
4. Gate 10 in CI, `verify-planted`, `formal` and `proofs` filters
5. P3: trusted list and its check in `just lint`
6. `AGENTS.md`; full CI run; remove the trial worktree

## Complexity Tracking

No violations to justify.
