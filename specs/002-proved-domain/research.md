# Research: Proved Domain Rules

Feature: [spec.md](spec.md) · Plan: [plan.md](plan.md)

Evidence: the Verus trial of 2026-12-05 (worktree `.claude/worktrees/agent-a4664bf95b616a1dc`,
uncommitted). It proved `Version::next`, `Position::new`, `TaskList::can_add`, and
`TaskList::next_position` (14 items verified, 0 errors, 26 s warm) and rejected 5 planted bugs.

## R1. How proof code sits in product code (FR-011, constitution XI)

- **Decision**: attribute style. Each proved item carries
  `#[cfg_attr(verus_only, verus_verify)]` and `#[cfg_attr(verus_only, verus_spec(...))]`.
  `vstd` and `verus-trusted` are optional dependencies of `domain` behind a `verus` feature.
  Type specifications that need the `verus!` macro (e.g. opaque specs for `TaskId`,
  `Timestamp`, `TaskTitle`) live in one module, `domain::verus_specs`, compiled only under
  `#[cfg(verus_only)]`.
- **Rationale**: the trial showed normal builds, clippy, coverage, and mutation testing ignore
  the attributes. `cfg(verus_only)` is set only by `cargo verus`, so release builds and the
  image never compile proof code. Plain `rustc` with the feature on also compiles cleanly
  (tested), so `--all-features` runs stay green.
- **Alternatives considered**:
  - `verus!` around product code: every build would depend on the Verus macros; rejected
  - A separate proof crate that copies the domain functions: proves a copy, not the shipped
    code; rejected
  - External specs only (`assume_specification` on product functions): states rules without
    proving them; rejected

## R2. `unsafe` in Verus-generated code (constitution Standards)

- **Decision**: keep `unsafe_code = "forbid"` in every crate, `verus-trusted` included. Only
  `just verify` sets `RUSTFLAGS=--cap-lints=warn`.
- **Rationale**: tested on 2026-12-05: without the cap, Verus rejects its own expansion
  (`usage of an unsafe block`); with it, 14 verified, 0 errors. Normal builds and clippy keep
  `forbid` and pass, because plain `rustc` expands `verus!` without `unsafe`.
- **Alternatives considered**: `deny` instead of `forbid` in the domain crate with a local
  `allow`; weakens the rule for every build; rejected.

## R3. Where real status changes decide "stale" (spec FR-006, clarification 1)

- **Decision**: the repository locks the task row (`SELECT … FOR UPDATE`, new query
  `lock_task_for_status.sql`), builds the `Task`, calls the proved `Task::change_status`, and
  then writes the result with an `UPDATE` that has no version predicate
  (`update_task_status.sql`, rewritten). If `change_status` returns `StaleVersion`, the
  repository returns `Stale(current)` with the task as read. Idempotency claim and completion
  stay in the same transaction.
- **Rationale**: the add-task path already works this way (`lock_list_for_add.sql`, then
  `TaskList::next_position`). The lock serializes writers to one task; the decision is proved.
  The TLA+ action `Mark` stays valid: it states an atomic check-and-set, which the locked
  transaction implements.
- **Cost**: one extra statement on every status change (lock-and-read, then write), instead of
  one compare-and-set. The stale path drops its extra `select_task.sql` read. Gate 9 checks the
  p95 ≤ 25 ms budget.
- **Alternatives considered**: keep the SQL compare-and-set and prove the Rust rule as a
  reference (spec option B), or trust the SQL (option C); both leave the real decision unproved;
  rejected by the user.

## R4. Which functions are proved

- **Decision**: every function in `crates/domain` that implements a rule of 001 FR-010, FR-018,
  or FR-023 (catalog in [data-model.md](data-model.md#proved-rules)): `Task::change_status`,
  `Version::new`, `Version::next`, `Position::new`, `TaskList::can_add`,
  `TaskList::next_position`, `TaskList::add_task`, `TaskList::restore`.
- **Rationale**: constitution XI covers every rule in domain code, not only the 4 of the trial.
  `restore` (rejects stored lists over 100 tasks or with gaps in positions) and `add_task` (used
  by the in-memory repository) apply the same rules.
- **`crates/features`**: no pure decision function exists; `set_task_status` and `add_task` map
  repository outcomes to results. Nothing to prove there; recorded in the plan.
- **Risk**: `restore` and `add_task` need `Vec` specs from `vstd` and opaque type specs for
  `Task` fields; the trial did not reach them. Order the tasks so `change_status` (P1) comes
  first and these come last.

## R5. Spec constants in proof statements (constitution IX)

- **Decision**: proof statements use named spec constants defined once in
  `domain::verus_specs`, e.g. `SPEC_MAX_TASKS = 100` (FR-023) and `SPEC_MAX_VERSION =
  2_147_483_647` (001 T157), each with a comment naming its requirement. The product constants
  (`TaskList::MAX_TASKS`, `Version::MAX`) stay the single runtime source.
- **Rationale**: IX forbids unnamed literals. Referencing `TaskList::MAX_TASKS` from the proof
  would let a change of the constant pass unnoticed (the spec edge case "100 → 101 in one place"
  must fail). This mirrors the IX pattern for OpenAPI limits: a second statement of the spec
  value, tied to the code by a check (here the proof itself).
- **Alternatives considered**: literals in each `ensures` (the trial); violates IX; rejected.

## R6. Planted bugs (FR-008, FR-017, clarification 2)

- **Decision**: one unified-diff patch per planted bug in `proofs/planted/`, named
  `<rule>-<bug>.patch` (e.g. `change-status-accepts-stale.patch`). `scripts/check-planted-bugs.sh`
  creates a temporary `git worktree` under `target/planted/`, applies each patch there with
  `git apply`, runs the proof check with the shared `CARGO_TARGET_DIR`, and fails if any patch
  verifies. It removes the worktree on exit.
- **Rationale**: patches are reviewable, versioned, and cannot touch the working tree. A shared
  target directory keeps each run to a domain-crate recompile (≈ 5–10 s); 8 bugs fit the
  2-minute warm budget (SC-005). Shell, not Python (project rule); ShellCheck covers it.
- **Stale patches**: if a patch no longer applies, the script fails and names it; a refactor
  must update its planted bugs.
- **Alternatives considered**: in-place `git apply` with a revert trap (an interrupted run
  leaves a planted bug in the tree); cargo-mutants against Verus (no Verus integration, random
  mutants instead of chosen bugs); both rejected.

## R7. Tool pins and installation (constitution Tooling parity)

- **Decision**: the justfile pins `verus_version` (release `0.2026.11.29.f823b28`), the release
  zip SHA-256, `verus_rust_toolchain` (`1.100.0`), and `vstd` stays pinned in `Cargo.toml`
  (`=0.0.0-2026-11-29-0413`). Recipe `verus-tools` downloads the zip once into
  `.cache/verus/<version>/`, checks the hash, and installs the toolchain with `rustup`
  (`--profile minimal`). `just verify` depends on it. CI calls the same recipe.
- **Rationale**: same pattern as `tla-tools` (pinned version, cached download). One command
  locally and in CI (FR-013).
- **Upgrades**: a Verus upgrade changes 3 pins together (version, hash, Rust toolchain, plus
  `vstd`); Dependabot does not track them. Record this in `AGENTS.md`.

## R8. Gate 10 in CI (FR-012, FR-014, FR-018)

- **Decision**: new job `verify`, "Gate 10 · Code proofs and planted bugs (just verify)",
  `needs: changes`, runs when `changes.outputs.proofs == 'true'`. It caches
  `.cache/verus`, the `1.100.0` toolchain, and `target/verus` (keyed on `Cargo.lock`, the Verus
  pin, and the Rust pin). `ci-ok` adds `verify` to `needs`; `skipped` passes only when the path
  filter skipped it. Timeout: 15 minutes; a failed download, hash mismatch, or timeout fails
  the gate.
- **Path filter**: new filter `proofs` in `.github/ci-paths.yml`:
  `crates/**/*.rs`, `**/Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `proofs/**`, plus the
  existing `ci` filter (CI configuration and justfile run every gate). Pushes to main run every
  gate, as today.
- **Alternatives considered**: a step inside gates 2–3 (couples proof time to test time and
  hides which failed); rejected.

## R9. Model check only when the model changes (FR-015, FR-016)

- **Decision**: new filter `formal` (`specs/*/formal/**`); job `tlc` runs when
  `changes.outputs.formal == 'true'`, when the `ci` filter matches, or on a push to main.
- **Scope note**: pushes to main keep running every gate (current design, the main baseline).
  FR-015 and SC-006 therefore apply to pull requests. Flagged for `/speckit-analyze`.
- **Rationale**: the model never reads the code (TLC has found nothing since `e0537bb`); its
  inputs are the files under `formal/`, the TLA+ tools pin, and CI configuration.

## R10. Trusted list and its check (FR-009, FR-010)

- **Decision**: one file, `proofs/trusted-list.md`, a table with columns: ID, assumption,
  requirement, why not proved, covering tests (backticked test names). Format in
  [contracts/trusted-list.md](contracts/trusted-list.md); first entries in
  [data-model.md](data-model.md#trusted-list).
  `scripts/check-trusted-list.sh` runs in `just lint` (gate 1) and fails if a named test does not
  exist (`fn <name>` under `crates/*/tests` or `crates/*/src`, `test('<name>'` under `ui/`).
  The tests themselves run in their own gates (2–3, 5, 7, 8); a failing test fails CI there.
- **Rationale**: gate 1 always runs, so a renamed or deleted test cannot leave a dangling entry.
- **Alternatives considered**: list inside the plan only (not checkable by CI); rejected.

## R11. Constitution Check item in the plan template

- **Decision**: no template override. The core plan template derives its gates from the
  constitution ("Gates determined based on constitution file"), which now lists the XI item.
- **Rationale**: an override would restate the constitution (IX).
