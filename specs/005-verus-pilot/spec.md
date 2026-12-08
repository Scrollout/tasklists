# Feature Specification: Verus Pilot for Pure API Code

**Feature Branch**: `005-verus-pilot`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Verus pilot for pure api code: prove the rules of `unreadable` and
`percent_decode` in `crates/api/src/static_files.rs` with Verus, under constitution v3.11.0
Principle XI (pure `api` functions that the plan names for proof). Derive the rules from the
code, its doc comments, and its tests; state what the code does, not what it should do. Reuse
the Verus setup of `crates/domain` and `specs/002-proved-domain/` (verus feature,
verus-trusted, planted bugs, trusted list, gate 10). Proof annotations must not change
behavior; the existing tests in `crates/api/tests/static_files.rs` guard any rewrite. Verus
does not support async (https://verus-lang.github.io/verus/guide/features.html), so only these
pure functions are in scope. Evidence only: every decision cites research, a reliable source,
or repo evidence. Keep build output on disk, never under /tmp (RAM-backed). Do not commit,
push, or merge."

In this spec, **System** means the Tasklists application together with its build and CI checks.
**001 / 002 / 004 FR-xxx** names a requirement of that feature. **Path** means the path part of a
request URL as received, before any decoding. **Segment** means a part of the path between two
`/` characters, or before the first or after the last one; empty segments count.

**Sources of the rules** (repo evidence, commit `12d34bb`):

- Code: `crates/api/src/static_files.rs` (`unreadable`, `percent_decode`, constants
  `MAX_SEGMENT_BYTES = 255`, `MAX_PATH_BYTES = 4096`), added in commit `79b676d`
- Doc comment of `unreadable`: a NUL byte, a segment over `NAME_MAX`, or a path over
  `PATH_MAX` make the file system reject the path; `ServeDir` answers `500` for these
- Tests: `paths_the_file_system_rejects_fall_back_like_any_unknown_path`,
  `us3_02_a_255_byte_file_name_is_served` in `crates/api/tests/static_files.rs`
- Requirements: 001 research R9 (SPA fallback, `404` for a missing hashed asset), 004 FR-009
  and its edge case "a percent-encoded character counts as its decoded byte"
- Standard library: `u8::from_str_radix` accepts an optional leading `+` sign
  (https://doc.rust-lang.org/std/primitive.u8.html#method.from_str_radix). A run of a copy of
  `percent_decode` on 2026-12-07 confirmed: `%+0` → byte 0, `%+a` → byte 10, `%-1` → kept as
  3 bytes

## User Scenarios & Testing *(mandatory)*

The actor in every story is the **maintainer**: the person who reviews and merges changes.
Clients of the static UI see no change; the behavior of the paths in scope stays exactly as it
is at commit `12d34bb`.

### User Story 1 - Segment decoding is proved for every input (Priority: P1)

The maintainer relies on a machine-checked proof, not on sampled tests, of how a path segment
is decoded before its length and NUL check. The proof covers every possible segment. If a later
change alters the decoding, the proof check fails and the change cannot be merged.

**Why this priority**: The readability decision (US2) reads only the decoded bytes. A wrong
decode makes every later check wrong. The existing tests reach 2 decode cases (`%00`, `%61`);
the decoder has more branches (e.g. `%` near the end, non-hex bytes, a `+` sign).

**Independent Test**: Run the proof check on the unchanged rule → it passes. Plant a bug that
decodes a `%` with only one byte after it → the proof check fails and names the decode rule.

**Acceptance Scenarios**:

1. **Given** the decode rule is stated, **When** the proof check runs on code that meets it,
   locally or in CI, with the same single command, **Then** both runs pass with zero errors
2. **Given** the segment `%41`, `%2f`, or `%2F`, **When** it is decoded, **Then** the result is
   the one byte `A`, `/`, or `/`
3. **Given** the segment `%+0` or `%+a`, **When** it is decoded, **Then** the result is the one
   byte 0 or 10
4. **Given** the segment `%`, `%4`, `%zz`, `%-1`, `% 1`, or `%1 `, **When** it is decoded,
   **Then** every byte is kept as it is (e.g. `%4` → `%`, `4`)
5. **Given** the segment `%%41` or `%2541`, **When** it is decoded, **Then** the result is `%A`
   or `%41`: a kept `%` can start the next escape, and a decoded byte is never decoded again
6. **Given** any segment, **When** it is decoded, **Then** the result has at most as many bytes
   as the segment
7. **Given** a change that breaks the decode rule, **When** the proof check runs, **Then** it
   fails, names the rule and its requirement, and the merge is blocked

---

### User Story 2 - The readability decision is proved for every path (Priority: P2)

The maintainer relies on a machine-checked proof of which paths count as unreadable: a path the
file system would reject instead of reporting "not found". The proof covers every possible
path.

**Why this priority**: The decision picks the SPA fallback or `404` instead of a `500` (001
R9). The boundaries (255 decoded bytes, 4096 raw bytes) are off-by-one risks; 004 FR-009 needed
a test for exactly one of them.

**Independent Test**: Run the proof check → it passes. Plant one bug per boundary (e.g. `>`
changed to `>=` on the segment limit, `>=` changed to `>` on the path limit, the NUL check
removed) → the proof check fails for each.

**Acceptance Scenarios**:

1. **Given** a path of 4096 or more bytes, **When** its readability is decided, **Then** it is
   unreadable, whatever its segments hold
2. **Given** a path of at most 4095 bytes, **When** its readability is decided, **Then** it is
   unreadable if and only if one of its segments decodes to more than 255 bytes or to bytes
   that contain byte 0
3. **Given** a segment of 255 `a` bytes, or of 254 `a` bytes followed by `%61` (257 raw bytes),
   in a path of at most 4095 bytes, **When** readability is decided, **Then** the path is
   readable
4. **Given** a segment that decodes to 256 bytes, **When** readability is decided, **Then** the
   path is unreadable
5. **Given** the path `/%00` or `/%+0`, **When** readability is decided, **Then** it is
   unreadable
6. **Given** the path `/a%2Fb`, **When** readability is decided, **Then** it has the one
   non-empty segment `a%2Fb`, which decodes to the 3 bytes `a/b`; the decoded `/` does not split
   it
7. **Given** the path `/`, an empty path, or a path with empty segments (e.g. `//a`), **When**
   readability is decided, **Then** each empty segment decodes to 0 bytes and alone does not
   make the path unreadable
8. **Given** each proved boundary, **When** its planted bug is in place, **Then** the proof
   check fails and names the rule and its requirement

---

### User Story 3 - The pilot keeps behavior and lists what is not proved (Priority: P3)

The maintainer sees that the proofs change no behavior, that the shipped build holds no proof
code, and that one trusted list names every part of the static-path decision the proofs do not
cover, with the test that covers it.

**Why this priority**: A proof only covers what it states. The callers of the two functions
are `async` middleware, which Verus does not support
(https://verus-lang.github.io/verus/guide/features.html); their part of the decision needs a
named test instead.

**Independent Test**: Run every test of `crates/api/tests/static_files.rs` and the new example
tests before and after the change → all pass both times. Read the trusted list → every entry
names an existing test.

**Acceptance Scenarios**:

1. **Given** the code at commit `12d34bb`, **When** the example tests of each decode and
   readability case in US1 and US2 run, **Then** they pass before any proof change is made
2. **Given** the proof change is complete, **When** the tests of `crates/api/tests/static_files.rs`
   and the example tests run, **Then** they all pass
3. **Given** the application build that ships, **When** its dependencies are listed, **Then**
   it contains no proof code and no proof library
4. **Given** the trusted list, **When** the maintainer looks up how an unreadable path becomes
   the SPA fallback or a `404`, or why the file system rejects such a path, **Then** an entry
   states the assumption, why it is not proved, and the test that covers it
5. **Given** each planted bug of US1 and US2 is kept in the repository, **When** gate 10 runs,
   **Then** the proof check rejects each one; **if** a planted bug no longer applies, gate 10
   fails and names it
6. **Given** a pull request that changes Rust code in `crates/api`, **When** CI runs, **Then**
   gate 10 runs and checks the API proofs and their planted bugs
7. **Given** the proof check or the planted-bug check runs, **When** it builds code, **Then**
   all build output goes to a folder under the repository's build directory on disk, not to
   `/tmp`

---

### Edge Cases

- `%` followed by `+` and one hex digit (e.g. `%+0`) decodes to that digit's value, because
  the standard-library parse accepts a leading `+`. The path `/%+0` is therefore unreadable.
  This is current behavior; the rule states it and no change alters it (FR-001, FR-002)
- `%` followed by `-` and a hex digit, by fewer than two bytes, or by any byte that is not a hex
  digit (including a non-ASCII byte) is kept as it is (FR-001)
- Hex digits in either case decode the same (`%2f` = `%2F`) (FR-001)
- A decoded byte is never decoded again: `%2541` → `%41` (FR-001)
- The path is split at `/` before decoding: `%2F` inside a segment does not start a new segment
  (FR-002)
- The segment limit counts decoded bytes; the raw segment can be longer than 255 bytes and still
  be readable (FR-002)
- The path limit counts raw bytes, before decoding, and is reached at exactly 4096 bytes. The
  doc comment says "over `PATH_MAX`"; the code rejects a path of exactly 4096 bytes, and the
  rule states the code (FR-002)
- Empty segments (leading, trailing, or doubled `/`) are readable on their own (FR-002)
- The functions must be rewritten for the proof tool to accept them (e.g. a library call with no
  proof specification) → example tests of every stated case run on the unchanged code first, and
  the rewrite must pass them and the existing tests (FR-004)
- The proof tool cannot check the `api` crate as it is (e.g. because of its `async` code or its
  dependencies) → the plan decides, from research, where the two functions live so the proof
  tool can check them; behavior stays the same (FR-003, FR-004)
- A change weakens a stated rule until it no longer constrains the code, or marks a proved
  function as trusted → its planted bug now passes the proof check, and gate 10 fails (FR-006)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** (Ubiquitous): System SHALL hold a machine-checked proof, covering every possible
  segment, that decoding reads the segment's bytes from left to right and, at each position,
  if the byte is `%` and the next two bytes are two hex digits (either case) or `+` followed by
  one hex digit, emits the one byte of that hex value and moves 3 bytes on; otherwise emits the
  byte as it is and moves 1 byte on (US1)
- **FR-002** (Ubiquitous): System SHALL hold a machine-checked proof, covering every possible
  path, that a path is unreadable if and only if it has at least 4096 bytes, or one of its
  segments, decoded by the rule of FR-001, has more than 255 bytes or contains byte 0 (US2;
  001 research R9; 004 FR-009)
- **FR-003** (Ubiquitous): System SHALL ship an application whose behavior is unchanged by the
  proofs and which contains no proof code and no proof library (US3.2, US3.3; constitution XI)
- **FR-004** (Ubiquitous): System SHALL hold, before any change to the code of the two
  functions, one example test for each decode and readability case of US1 scenarios 2 to 5 and
  US2 scenarios 1 to 7, run against the unchanged code; these tests and the tests of
  `crates/api/tests/static_files.rs` SHALL pass before and after the change (US3.1, US3.2)
- **FR-005** (Ubiquitous): System SHALL keep, on the one trusted list, each part of the
  static-path decision that is not proved (e.g. that the middleware turns an unreadable path
  into the SPA fallback or a `404`, that the file system rejects such a path, each assumed
  standard-library fact), with the reason and the automated test that covers it; assumed
  standard-library facts SHALL live in the one trusted-facts crate (US3.4; constitution XI)
- **FR-006** (Ubiquitous): System SHALL keep in the repository, for each rule of FR-001 and
  FR-002 and for each boundary of FR-002 (255 decoded bytes, 4096 raw bytes, byte 0), at least
  one planted bug that the proof check rejects, and SHALL re-check every planted bug on every
  run of gate 10 (US1.7, US2.8, US3.5)
- **FR-007** (Unwanted behavior): **If** a change breaks a rule of FR-001 or FR-002, **then**
  System SHALL fail gate 10, name the rule and its requirement, and block the merge (US1.7,
  US2.8)
- **FR-008** (Event-driven): **When** a pull request or a push to the main branch changes Rust
  code in `crates/api`, System SHALL run the API proofs and their planted bugs in gate 10, with
  the same single command the maintainer runs locally, and report the same result (US1.1,
  US3.6; 002 FR-012, FR-013)
- **FR-009** (Unwanted behavior): **If** a planted bug of this feature is accepted by the proof
  check or no longer applies to the code, **then** System SHALL fail gate 10 and name the
  planted bug (US3.5; 002 FR-017, FR-019)
- **FR-010** (Ubiquitous): System SHALL write all build output of the proof check and the
  planted-bug check to the repository's build directory on disk, never to `/tmp` (US3.7)

### Key Entities

- **Decode rule**: the byte-by-byte statement of FR-001; it maps a segment to its decoded bytes
- **Readability rule**: the statement of FR-002; it maps a path to readable or unreadable
- **Planted bug**: a saved change that breaks one rule or boundary; the proof check must reject
  it (as in 002)
- **Trusted-list entry**: one assumption the API proofs rely on and do not prove, with its
  reason and covering test (the list of 002, extended)
- **Example test**: a test of one stated case, run on the unchanged code to pin current behavior
  before any rewrite

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The proof check reports 0 errors for both rules, locally and in CI, with the same
  command
- **SC-002**: 100% of the planted bugs of this feature are rejected, with at least 1 per rule
  and 1 per boundary (at least 4 in total: 1 decode, 3 boundaries)
- **SC-003**: 100% of the tests of `crates/api/tests/static_files.rs` (11 today) and of the new
  example tests pass before and after the change
- **SC-004**: The shipped application's dependency list holds 0 proof libraries
- **SC-005**: 100% of the trusted-list entries for this feature name a test that exists and
  passes in CI
- **SC-006**: 0 bytes of proof or planted-bug build output are written under `/tmp`

## Assumptions

- Scope is the two pure functions `unreadable` and `percent_decode`. The `async` middleware
  that calls them (`spa_guard`, `immutable_guard`) and the other middleware of
  `static_files.rs` are out of scope for proof (Verus guide, "Supported Rust features")
- The proved rules state the code at commit `12d34bb`, including the `+` sign case and the
  4096-byte boundary. If a stated case is a defect, fixing it is a separate feature with its
  own spec
- The Verus pin, the `vstd` version, the trusted-facts crate, the trusted list, the planted-bug
  format, and gate 10 of feature 002 are reused (`justfile` `verus_*`, `proofs/README.md`,
  `crates/verus-trusted`). Extending them from `crates/domain` to the API code is in scope
- The CI path filter `proofs` already matches `crates/**/*.rs` (`.github/ci-paths.yml`), so a
  change to `crates/api` already starts gate 10
- The plan settles, from research, how the proof tool checks code in the `api` crate (its
  `async` code and dependencies), and names the two functions for proof as constitution XI
  requires
- The example tests pin current behavior, so they pass on first run. They guard a rewrite; they
  do not drive new behavior, so constitution III ("tests fail before the code") does not apply
  to them
- No behavior changes, so the TLA+ models and gate 4 are unaffected
