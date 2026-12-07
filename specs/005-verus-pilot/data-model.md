# Data Model: Verus Pilot for Pure API Code

Feature: [spec.md](spec.md) · Plan: [plan.md](plan.md) · Research: [research.md](research.md)

No database schema change. No API contract change. No runtime behavior change.
Rule IDs continue the 002 catalog (`specs/002-proved-domain/data-model.md`, PR-1 to PR-8).

## Proved rules

Each rule is a Verus `ensures` on functions in `crates/api/src/static_files.rs`
(research R2, R4).

| ID | Function | Statement (plain words) | Spec FR | Source | Planted bugs |
|----|----------|-------------------------|---------|--------|--------------|
| PR-9 | `percent_decode` | Result = `spec_decode_from(segment, 0)`: left to right; at `%` with two more bytes whose escape value exists, emit that byte and move 3; else emit the byte and move 1 | 005 FR-001 | 001 R9, 004 FR-009 | advances-two |
| PR-9 | `escape_value` | Result = `spec_escape(first, second)`: two hex digits (either case) → `16·high + low`; `+` and one hex digit → that digit; else `None` | 005 FR-001 | `u8::from_str_radix` docs | drops-plus |
| PR-10 | `unreadable` | Result = `spec_unreadable(path bytes)`: length ≥ `SPEC_MAX_PATH_BYTES`, or some segment whose decoded bytes number more than `SPEC_MAX_SEGMENT_BYTES` or contain byte 0 | 005 FR-002 | 001 R9, 004 FR-009 | segment-at-255, path-over-4096, ignores-nul |

Helper functions with their own `ensures` (used by the rules, no planted bug of their own):

| Function | `ensures` |
|----------|-----------|
| `hex_digit(byte)` | `Some(hex_value(byte))` if `is_hex(byte)`, else `None` |
| `segment_end(path, index)` | `index ≤ r ≤ len`; `r = len` or `path[r] = /`; no `/` in `[index, r)` |
| `contains_zero(bytes)` | `true` exactly if some byte is 0 |

## Spec functions

One `#[cfg(verus_only)] verus! { … }` block in `static_files.rs` (research R4).

| Name | Meaning |
|------|---------|
| `SPEC_MAX_SEGMENT_BYTES` | 255 (`NAME_MAX`), 005 FR-002 |
| `SPEC_MAX_PATH_BYTES` | 4096 (`PATH_MAX`), 005 FR-002 |
| `is_hex(b)` | `b` is `0`–`9`, `A`–`F`, or `a`–`f` |
| `hex_value(b)` | Value 0–15 of a hex digit |
| `spec_escape(first, second)` | Escape value of the two bytes after `%`, or `None` |
| `spec_decode_from(s, i)` | FR-001 decoding of `s` from index `i`; `spec_decode(s) = spec_decode_from(s, 0)` |
| `is_segment(p, a, b)` | `p[a..b]` is a segment: `a = 0` or `p[a-1] = /`; `b = len` or `p[b] = /`; no `/` in between |
| `bad_segment(seg)` | Decoded length > `SPEC_MAX_SEGMENT_BYTES`, or decoded bytes contain 0 |
| `spec_unreadable(p)` | `len ≥ SPEC_MAX_PATH_BYTES` or `exists a, b: is_segment(p, a, b) && bad_segment(p[a..b])` |

## Planted bugs

Location `proofs/planted/`; format of 002 (`contracts/just-verify.md` of 002, header
`# <rule> · <function> · <requirement>: <bug>`). Each was rejected in the spike (research R5).

| File | Rule · function | Bug | Spike error |
|------|-----------------|-----|-------------|
| `us1_03-escape-value-drops-plus.patch` | PR-9 · `escape_value` | `+` and a hex digit give `None` | postcondition not satisfied |
| `us1_02-percent-decode-advances-two.patch` | PR-9 · `percent_decode` | After an escape, move 2 bytes, not 3 | invariant not satisfied at end of loop body |
| `us2_01-unreadable-path-over-4096.patch` | PR-10 · `unreadable` | `>=` → `>` on the path limit | invariant not satisfied before loop |
| `us2_03-unreadable-segment-at-255.patch` | PR-10 · `unreadable` | `>` → `>=` on the segment limit | postcondition not satisfied |
| `us2_05-unreadable-ignores-nul.patch` | PR-10 · `unreadable` | Byte-0 check removed | postcondition not satisfied |

Total: 2 rules, 5 planted bugs (SC-002: at least 4; 1 per rule, 1 per boundary).

## Trusted-list entries

New rows of `proofs/trusted-list.md` (format: [contracts/trusted-list.md](contracts/trusted-list.md)).

| ID | Assumption | Requirement | Why not proved | Covering tests |
|----|------------|-------------|----------------|----------------|
| TL-14 | `spa_guard` reads the path as received (not decoded) and replaces an unreadable path with `/`, so the SPA fallback answers | 001 R9, 005 FR-002 | HTTP layer | `paths_the_file_system_rejects_fall_back_like_any_unknown_path` |
| TL-15 | `immutable_guard` answers `404` for an unreadable hashed-asset path, never `index.html` | 001 R9, 005 FR-002 | HTTP layer | `paths_the_file_system_rejects_fall_back_like_any_unknown_path`, `missing_immutable_asset_is_404_not_cached_index` |
| TL-16 | The file system rejects a NUL byte, a name over 255 bytes, or a path of 4096 bytes or more, and accepts a 255-byte name; `ServeDir` answers `500` for a rejected path | 004 FR-009, 005 FR-002 | I/O and SQL | `paths_the_file_system_rejects_fall_back_like_any_unknown_path`, `us3_02_a_255_byte_file_name_is_served` |

TL-9 (Verus, Z3, and `vstd` check proofs correctly) also covers the vstd specifications the
rewrite calls and the `stmt_expr_attributes` gate seen only by Verus (research R3, R6).

Completeness rows:

| Requirement | Part | Covered by |
|-------------|------|------------|
| 005 FR-001 | A segment decodes left to right, `%` + escape → one byte, else the byte as is | PR-9 |
| 005 FR-002 | A path of 4096 bytes or more is unreadable | PR-10 |
| 005 FR-002 | A segment decoding to more than 255 bytes or to byte 0 makes the path unreadable | PR-9, PR-10 |
| 005 FR-002 | The middleware turns an unreadable path into the SPA fallback or `404` | TL-14, TL-15 |
| 005 FR-002 | The file system rejects exactly these paths | TL-16 |

## Example tests

Unit tests in `#[cfg(test)] mod tests` of `static_files.rs`, written and run on commit
`12d34bb` before any proof change (FR-004, research R8). One per case; names follow the
scenario.

| Scenario | Case | Expected |
|----------|------|----------|
| US1.2 | `%41`, `%2f`, `%2F` | `A`, `/`, `/` |
| US1.3 | `%+0`, `%+a` | byte 0, byte 10 |
| US1.4 | `%`, `%4`, `%zz`, `%-1`, `% 1`, `%1 ` | bytes kept as they are |
| US1.5 | `%%41`, `%2541` | `%A`, `%41` |
| US2.1 | 4096-byte path of short segments | unreadable |
| US2.2 | 4095-byte path, readable segments; same with one bad segment | readable; unreadable |
| US2.3 | 255 × `a`; 254 × `a` + `%61` | readable |
| US2.4 | segment decoding to 256 bytes | unreadable |
| US2.5 | `/%00`, `/%+0` | unreadable |
| US2.6 | `/a%2Fb` | readable; decodes to `a/b` |
| US2.7 | `/`, empty path, `//a` | readable |

Added with the rewrite: `escape_value_matches_from_str_radix_for_every_byte_pair` (all 65,536
pairs, research R2).

## Entities

- **Proved rule**: ID, functions, statement, spec FR, planted bugs. Lives in code as the
  `verus_spec` attributes; this table is its index.
- **Planted bug**: one patch; targets one function of one rule; Verus must reject it inside
  that function (002 R6).
- **Trusted-list entry**: one row, `TL-<n>` never reused; reason from the allowed list.
- **Example test**: pins one stated case on the unchanged code.
