# Quickstart: Validate Rust Test Hardening

**Feature**: `004-rust-test-hardening` | **Plan**: [plan.md](plan.md)

## Prerequisites

- `PATH` includes `$HOME/.cargo/bin`; Docker reachable (rootless:
  `DOCKER_HOST=unix:///run/user/1000/docker.sock`).
- Count test containers with:
  `docker ps -aq --filter label=tasklists.test | wc -l` → expect `0` before each check.

## Q1 · No containers left after direct runs (SC-001, US1.1–US1.3, FR-006)

Run each 5 times, without `just`, and count after each run:

```bash
cargo nextest run -p repository
cargo nextest run -p api
cargo test -p repository
cargo test -p api
```

Expected: the count is `0` after every run. Today: 27 (repository) and 31 (API) under nextest.

## Q2 · Interrupt and kill (US1.4, US1.5)

- Start `cargo nextest run -p api` and press Ctrl-C while tests run. Expected: the run exits,
  then the count is `0`.
- Make sure that no other test run is active: this command kills all test processes.
- Start `cargo nextest run -p api`, then kill its test processes:
  `pkill -KILL -f target/debug/deps/`. Expected: containers remain.
- Then run `cargo nextest run -p repository`. Expected: after it ends, the count is `0`.

## Q3 · Mutation run (SC-002, SC-004)

On GitHub: add the label `mutants` to the pull request (workflow `mutants.yml`, 8 shards). Locally,
one shard at a time (about 3–4 h for all 8 on 15 GB RAM):

```bash
for k in $(seq 0 7); do just mutants-api-repo "$k/8"; done
just mutants-api-repo-check 8
```

Expected: no container-engine failure, and the count is `0` after each shard (today: 587 piled
up). The check expects 0 missed and 0 timed out among the mutants of `crates/api/src/dto.rs`,
`crates/api/src/static_files.rs`, and `crates/repository/src/sweeper.rs` (today: 3 missed,
1 timeout, 1 missed in the sweep schedule).
`.cargo/mutants.toml` skips the functions Verus proves in gate 10 (research R16).

## Q4 · Repository tests are reliable (SC-003, US2)

```bash
for i in $(seq 20); do cargo nextest run -p repository || break; done
```

Expected: 20 of 20 pass.

## Q5 · Test time (SC-005)

Run `cargo test -p <package>` once with the old harness (commit 67e807d, its own worktree) and
once with the new one, back to back, warm build, load below 2.0. Drop the first round.

- Reported time: the sum of the `finished in` times of the test binaries. Expected: new ≤ old + 10%.
- Outside time: wall time minus reported time. Expected: new − old ≤ 0.5 s × the test processes
  that start a container (API 7, repository 9).
- Remove the old harness's containers after each of its runs; it leaves them behind.

## Q6 · Existing tests and gates (SC-006)

```bash
just lint
just test
just test-repo
just tlc
```

Expected:
- All pass.
- `just tlc` reports 220,718 distinct states for `TestContainerCleanup`.
- `_G1`, `_G2`, `_G3`, and `_R3` each report their expected violation.
- `git diff main -- crates/*/src` shows only the `sweeper::run` signature and its caller.
