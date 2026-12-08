# Implementation Plan: arc42 Architecture Documentation as an OKF Bundle with a Knowledge Graph

**Branch**: `006-arc42-okf-docs` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/006-arc42-okf-docs/spec.md`

## Summary

Write the arc42 architecture documentation of Tasklists as one OKF v0.3 bundle in
`docs/architecture/`: 12 section concepts, one concept per arc42 element, constitution principle,
and feature, about 200 concepts (research R3). Agents write it through the copied OKF skill
`okf-generate` and read it through `okf-consume` (R4). The OKF reference viewer makes the graph
view `viz.html` on demand; it is never committed (R7, Principle X).

Approach, from a spike on 2026-12-08 ([research.md](research.md)):

- Conformance: the OKF validator `validate.py --strict`, from the copied skill, in a
  digest-pinned Python container with hash-pinned PyYAML (R5). Spike: the OKF sample passes;
  a concept without `type` (W120) and a broken link (W115) fail
- Project rules the validator cannot check (required fields, repository paths, 12 sections,
  completeness of principles and features): one Vitest file in `ui/tests/repo/` (R6)
- Graph: a direct call of the viewer function needs only PyYAML; two runs gave identical files
  (R7). Gate 1 uploads `viz.html` as an artifact
- Drift: `just docs-check` in `just lint` (gate 1 runs on every pull request), 3 planted
  faults (R8), and the `AGENTS.md` rule (FR-021, R9)

## Technical Context

**Language/Version**: Markdown (CommonMark + GFM tables and footnotes) with YAML 1.2 frontmatter;
TypeScript (strict) for the repository check; Bash for the planted-fault hook; Python 3.13.18
only inside the pinned container, for the OKF tools (R12)

**Primary Dependencies**: OKF v0.3 at commit `527e81a` (skills, validator, viewer; Apache-2.0);
PyYAML `6.0.4` (hash-pinned); `yaml` npm package (existing); Vitest (existing); Docker (existing)

**Storage**: files in `docs/architecture/`; cache `.cache/okf/<commit>/` (gitignored)

**Testing**: `validate.py --strict`; `ui/tests/docs/architecture-docs.test.ts` (Vitest, node, own config);
planted patches in `tests/docs-planted/` through `scripts/check-planted-bugs.sh`; review steps
for FR-003, FR-004, FR-007 ([quickstart.md](quickstart.md) Q3)

**Target Platform**: GitHub (Markdown rendering), CI runners `ubuntu-24.04` (x86_64, the PyYAML
wheel is `musllinux_1_2_x86_64`), WSL2; the graph view in a browser with network access

**Project Type**: web service + SPA (existing); this feature adds documentation and its checks

**Performance Goals**: `just docs-check` warm under 30 s on about 200 files (a target, not yet
measured; tasks measure it); no product change

**Constraints**: no product code change; no value copied from its definition (Principle IX);
`viz.html` never committed (Principle X); no Python on the host; tools pinned by commit,
digest, and hash; build output on disk (`target/`, `.cache/`), never `/tmp`

**Scale/Scope**: about 200 concepts (R3); 21 FRs; 3 planted faults; 2 copied skills

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

Constitution v3.11.0. Result before research: **pass**. Result after design: **pass**.

### Required per-feature confirmations (Development Workflow & Quality Gates)

| Check                                                                        | Result     | Evidence                                                                                                                                                                                                                                       |
| ---------------------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P1 is an end-to-end tracer through UI → API → Features → Domain → Repository | Pass, note | No product path changes. As in 002 and 005, the P1 story runs end to end through its own path: root index → section concept → source file, checked by `just docs-check` in gate 1, merge blocked on failure. The sections describe every layer |
| Every FR, edge case, and P1 fault traces to a test                           | Pass       | Requirement → check table in [data-model.md](data-model.md#traceability-requirement--check); FR-003, FR-004, FR-007 have review steps (quickstart Q3); P1 faults: FR-005, FR-019                                                               |
| Layer and crate dependencies follow Principle IV                             | Pass       | No crate or dependency change                                                                                                                                                                                                                  |
| TLA+ model updated, or "No formal model change" with a reason                | Pass       | No formal model change: no domain state, transition, or concurrency rule changes (R11)                                                                                                                                                         |
| Each rule under Principle XI is proved, or on the trusted list               | Pass       | No rule in domain, feature, or `api` code                                                                                                                                                                                                      |
| OpenAPI contract covers every endpoint and error                             | Pass       | No API change                                                                                                                                                                                                                                  |
| Resource budgets unchanged                                                   | Pass       | No budget change; `docs/` and `.claude/` are outside the image build context (`.dockerignore`)                                                                                                                                                 |
| Principle IX for SQL, limits, config, UI text, error IDs                     | Pass       | Pins named once in the justfile ([contracts/docs-check.md](contracts/docs-check.md)); the bundle links to values and does not copy them (FR-004, quickstart Q3)                                                                                |
| Every artifact produced at image build time                                  | Pass       | No artifact enters the image; `viz.html` is generated on demand and gitignored (R7)                                                                                                                                                            |

### Principles

| Principle                   | Result     | How this plan complies                                                                                                                                                                              |
| --------------------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| I. Tracer-First             | Pass       | P1: root index, 12 section concepts, and the check of their sources, before any element concept. Setup holds only the Vitest file P1 needs; the skills, validator, and viewer come with US2 and US3 |
| II. Traceable Requirements  | Pass       | 21 FRs with acceptance scenarios; faults on the P1 path: FR-005 (no source), FR-019 (broken link, missing path)                                                                                     |
| III. Test-First             | Pass       | `architecture-docs.test.ts` cases are written first and fail on the empty bundle; planted patches prove the checks reject faults (R8)                                                               |
| IV. Layered Architecture    | Pass       | No change                                                                                                                                                                                           |
| V. Formally Verified Domain | Pass       | No formal model change (R11)                                                                                                                                                                        |
| VI. Contract-First API      | Pass       | No change                                                                                                                                                                                           |
| VII. Resource Efficiency    | Pass       | No runtime change                                                                                                                                                                                   |
| VIII. Container-Native      | Pass       | OKF tools run in a digest-pinned container (R5), like the other linters                                                                                                                             |
| IX. Single Source of Truth  | Pass       | See confirmation row above; the skills exist once (`.claude/skills/`), and `AGENTS.md` refers to them                                                                                               |
| X. Build-Time Compilation   | Pass       | "Generated code MUST NOT be committed": `viz.html` is gitignored (R7)                                                                                                                               |
| XI. Proved Domain Code      | Pass       | Not touched                                                                                                                                                                                         |
| Standards: tooling parity   | Pass       | `just docs-check` in `just lint` (gate 1) and in the pre-commit hook (R9); tool versions pinned in the justfile                                                                                     |
| Standards: stack            | Pass, note | The stack table names no documentation tool. The OKF tools run in a container, as Schemathesis (Python) does for gate 7; no new language enters project code (R12)                                  |

## Project Structure

### Documentation (this feature)

```text
specs/006-arc42-okf-docs/
├── plan.md              # This file
├── research.md          # Phase 0: R1–R12, spike evidence
├── data-model.md        # Phase 1: concept types, fields, relations, requirement → check
├── quickstart.md        # Phase 1: validation guide Q1–Q8
├── contracts/
│   ├── bundle-layout.md # tree, concept file, index rules
│   └── docs-check.md    # recipes, pins, planted patches, CI artifact
├── checklists/
│   └── requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
docs/architecture/                     # the bundle (contracts/bundle-layout.md)
├── index.md  log.md
├── sections/  building-blocks/  runtime/  deployment/  cross-cutting/
├── decisions/  quality/  risks/  glossary/  principles/  features/
└── viz.html                           # generated, gitignored
.claude/skills/
├── okf-generate/                      # copied from OKF 527e81a, unchanged (SKILL.md, references/, scripts/validate.py)
├── okf-consume/                       # copied unchanged (SKILL.md, references/, scripts/scan.py)
└── OKF-LICENSE.md                     # Apache-2.0 text from the OKF repository
ui/vitest.docs.config.ts                # Vitest config for tests/docs/ only (R6)
ui/tests/docs/architecture-docs.test.ts  # project checks (R6)
ui/tests/docs/fixtures/lifecycle/          # 3-concept OKF bundle: unverified, human-reviewed, deprecated (US2 #4, #5, #7)
ui/tests/repo/docs-planted-check.test.ts # exit codes of scripts/docs-planted-check.sh
tests/docs-planted/                    # d1–d3 patches (R8)
scripts/docs-planted-check.sh          # PROOF_CMD for the planted runner
justfile                               # okf_* pins; docs-check, docs-graph, docs-planted; lint calls them
lefthook.yml                           # pre-commit: docs/architecture/** → just docs-check
.github/workflows/ci.yml               # gate 1: upload artifact architecture-graph
.gitignore                             # docs/architecture/viz.html
AGENTS.md                              # FR-021 rule; skill paths; analyzer row; CI line
```

**Structure Decision**: the bundle lives in `docs/`, outside the image and outside the "code"
path filter (R2). The checks join the existing places: the justfile, `ui/tests/repo/`, the
planted runner, gate 1. No new CI job, no new crate.

## Implementation Order

1. Test first: `architecture-docs.test.ts` cases for P1 (12 sections in order, required fields,
   repository sources exist, values linked not copied, no diagrams, arc42 credit, no filler
   words); they fail on the empty bundle
2. P1 (US1): `docs/architecture/index.md`, `log.md`, `sections/index.md`, and the 12 section
   concepts, each sourced or stating what is missing; `just docs-check` (Vitest part) in
   `just lint`
3. P2 (US2): tests first (root frontmatter and indexes, trust tiers, skills, lifecycle, FR-002a,
   FR-006, FR-016a); then the lifecycle fixture; copy the two skills and the license; justfile pins;
   validator step in `just docs-check`; then the element, principle, and feature concepts
   through `okf-generate`, one directory at a time
4. P3 (US3): graph tests first; `just docs-graph`; gate 1 artifact upload
5. P4 (US4): tests first; `.gitignore` entry for `viz.html` (FR-020); the 3 planted patches,
   `scripts/docs-planted-check.sh`, `just docs-planted`; pre-commit command; `AGENTS.md` rule and rows
6. `just lint`; quickstart Q1–Q8 (review steps by the maintainer); CI run on the pull request

## Complexity Tracking

No violations to justify.
