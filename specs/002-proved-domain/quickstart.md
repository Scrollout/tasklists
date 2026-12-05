# Quickstart: Proved Domain Rules

Validation guide for feature 002. Commands run from the repository root, with
`export PATH="$HOME/.cargo/bin:$PATH"`. Contracts: [just-verify](contracts/just-verify.md),
[trusted list](contracts/trusted-list.md). Rules and planted bugs:
[data-model.md](data-model.md).

## 1. Prerequisites

- `rustup`, `just`, Docker (for gates 5–9), as for feature 001
- Network access once, for `just verus-tools` (Verus release zip and Rust toolchain)

## 2. Proof check (US1, US2)

```sh
just verify
```

Expected:

- `verify-proofs` → `verification results:: N verified, 0 errors` (N ≥ 8 rules plus helpers)
- `verify-planted` → one `rejected` line per patch in `proofs/planted/` (12 at first), exit 0
- Warm run ≤ 2 minutes (SC-005)

## 3. A planted bug is caught (US1 #2, US2 #4)

```sh
git apply proofs/planted/us1_02-change-status-accepts-stale.patch
just verify-proofs      # expected: fails, "postcondition not satisfied" on Task::change_status
git apply -R proofs/planted/us1_02-change-status-accepts-stale.patch
```

## 4. A weakened proof or a stale planted bug is caught (US1 #7, FR-017, FR-019)

`just repo-checks` tests both failure lines offline (`us1_07_*`). Against the real proofs, edit
one `ensures` clause of `Task::change_status` to `true`, then:

```sh
just verify-planted     # expected: "ACCEPTED — the proof of PR-1 no longer rejects this bug"
git checkout -- crates/domain/src/task.rs
```

## 5. Real status changes use the proved decision (US1 #3–6, FR-006)

```sh
just test         # gates 2–3: domain, features, api tests incl. us2_04 and us2_05
just test-repo    # gate 5: status_cas.rs (two concurrent changes store exactly one)
just build && just e2e   # gate 8: us2_04_second_concurrent_change_is_rejected_with_notice
just perf         # gate 9: p95 ≤ 25 ms with the extra lock read
```

Expected: all pass unchanged from feature 001 (SC-004).

## 6. Trusted list (US3)

```sh
just repo-checks   # Vitest, ui/tests/repo/; also part of just lint
```

Expected: all pass. Rename one test named in `proofs/trusted-list.md` →
`us3_02_every_named_test_exists` fails with `TL-<n> names missing test <name>`.

## 7. Shipped build has no proof code; tool failures fail gate 10 (US1 #9, #10)

```sh
just lint         # clippy -D warnings with forbid(unsafe_code); no cap-lints; runs repo-checks:
                  #   us1_09 (no vstd or verus-trusted in the api build), us1_10_* (offline)
just image-check  # gate 6: size, Trivy, structure test unchanged
```

## 8. Path filter (US4, FR-012, FR-015, FR-018)

On a pull request:

| Change | Gate 4 (TLC) | Gate 10 (proofs) |
|--------|--------------|------------------|
| Only `*.md` under `docs/` | skipped | skipped |
| `crates/domain/src/task.rs` | skipped | runs |
| `specs/001-tasklists-tracer/formal/Tasklists.tla` | runs | skipped |
| `justfile` or `.github/**` | runs | runs |

`just repo-checks` asserts each row (`ui/tests/repo/ci-paths.test.ts` runs `scripts/ci-decide.sh`);
the `changes` job prints the reason for each decision on the pull request. Pushes to main run
every gate.
