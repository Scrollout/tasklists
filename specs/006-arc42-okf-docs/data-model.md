# Data Model: arc42 Architecture Documentation as an OKF Bundle

Phase 1 of [plan.md](plan.md). The bundle is files only; this model names the concept types,
their places, their fields, and their relations. File layout and field rules:
[contracts/bundle-layout.md](contracts/bundle-layout.md).

## Bundle

| Field         | Value                                                                                                    | Source      |
| ------------- | -------------------------------------------------------------------------------------------------------- | ----------- |
| Root          | `docs/architecture/`                                                                                     | R2          |
| `okf_version` | `"0.3"`                                                                                                  | R1          |
| `title`       | Tasklists architecture (arc42)                                                                           | FR-010      |
| `description` | Scope, then "Use it for …" (form of the OKF sample bundles)                                              | FR-010      |
| `license`     | `LicenseRef-Proprietary`                                                                                 | R2          |
| Credit        | root frontmatter key `x-tasklists-structure`: arc42 template, `CC-BY-SA-4.0`, structure only, record R10 | FR-008, R10 |

## Concept types

Each concept has `type`, `title`, `description`, `sources` (one or more), and `generated`
(FR-012). The directory and the file-name rule fix the concept ID.

| Type                     | Directory          | File name                                                                       | One per                                                                                                 | Requirements            |
| ------------------------ | ------------------ | ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ----------------------- |
| `arc42 Section`          | `sections/`        | `NN-<arc42 name>.md`, NN = 01–12                                                | arc42 section                                                                                           | FR-001, FR-001a, FR-005 |
| `Building Block`         | `building-blocks/` | `<crate or part>.md` (level 1); `<crate>/<module>.md` (level 2)                 | level 1: each crate, the UI, the database, the image; level 2: modules of `domain`, `api`, `repository` | FR-002, FR-002a         |
| `Runtime Scenario`       | `runtime/`         | `<scenario>.md`                                                                 | scenario the source describes (e.g. a user story path)                                                  | FR-002                  |
| `Deployment Node`        | `deployment/`      | `<node>.md`                                                                     | container, Compose service, CI runner, registry                                                         | FR-002                  |
| `Cross-cutting Concept`  | `cross-cutting/`   | `<concept>.md`                                                                  | rule that applies across building blocks                                                                | FR-002                  |
| `Architecture Decision`  | `decisions/`       | `<feature>-r<N>.md` (research) or `stack-<concern>.md` (constitution stack row) | research entry `R<N>`; constitution stack row                                                           | FR-006                  |
| `Quality Scenario`       | `quality/`         | `<scenario>.md`                                                                 | quality goal or budget with a source                                                                    | FR-002                  |
| `Risk`                   | `risks/`           | `<risk>.md`                                                                     | risk or technical debt with a source                                                                    | FR-002, FR-005          |
| `Glossary Term`          | `glossary/`        | `<term>.md`                                                                     | term a spec or the constitution defines                                                                 | FR-002                  |
| `Constitution Principle` | `principles/`      | `<roman numeral>-<name>.md`                                                     | constitution principle I–XI                                                                             | FR-016a                 |
| `Feature`                | `features/`        | `<NNN-name>.md`                                                                 | folder `specs/NNN-*`                                                                                    | FR-016a                 |

Only the root `index.md` has frontmatter; each directory has an `index.md` without frontmatter
(FR-011, OKF §8). `log.md` at the root records changes (OKF §9).

## Section sources

The sources each section concept starts from. Every path exists at commit `e5b764d`. An agent
adds a source only if it supports a claim (FR-003); a claim with no source here or elsewhere
follows FR-005. "Constitution" means `.specify/memory/constitution.md`.

| Section                      | Planned sources                                                                                                                                                                                                                                                                                                     |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 01 Introduction and Goals    | Purpose and scope: `specs/001-tasklists-tracer/spec.md` (Input, User Stories 1–3, out of scope). Quality goals: constitution Principles II, III, VII, and the Standards (security, accessibility), each linked to its section 10 scenario. Stakeholders: the actors the specs name (user in 001, maintainer in 005) |
| 02 Architecture Constraints  | Constitution "Technology Stack & Engineering Standards" (stack table, standards, tooling parity), Principles VIII and X; `rust-toolchain.toml`; `SECURITY.md` (dependency time frames); `AGENTS.md` (Editor Setup)                                                                                                  |
| 03 Context and Scope         | Business context: `specs/001-tasklists-tracer/spec.md` (users share a list by its address). Technical context: `openapi/openapi.yaml` (paths), constitution stack row "UI hosting" (one origin), `compose.yaml` (`api`, `db`), `.github/workflows/ci.yml` (CI and image registry)                                   |
| 04 Solution Strategy         | Constitution Principles I, IV, V, VI, IX, X, XI and the stack table; `specs/001-tasklists-tracer/plan.md` (Summary)                                                                                                                                                                                                 |
| 05 Building Block View       | `Cargo.toml` (workspace members), `crates/*/Cargo.toml`, `crates/*/src/`, `ui/package.json`, `ui/src/`, `crates/repository/migrations/`, `Dockerfile`; constitution Principle IV; `scripts/check-layers.sh`                                                                                                         |
| 06 Runtime View              | Acceptance scenarios of `specs/001-tasklists-tracer/spec.md` (User Stories 1–3) and `specs/003-ui-property-tests/spec.md` (User Stories 1–4); `crates/api/src/routes/`, `crates/features/src/`, `crates/repository/src/sweeper.rs`; `formal/*.tla`                                                                  |
| 07 Deployment View           | `compose.yaml`, `Dockerfile`, `.github/workflows/ci.yml`, `AGENTS.md` (CI); constitution Principle VIII                                                                                                                                                                                                             |
| 08 Cross-cutting Concepts    | Constitution Principles VI (errors, concurrency, idempotency), VIII (logs, metrics, health), IX, and Standards (security, accessibility, time, IDs); `crates/api/src/problem_types.rs`; `ui/messages/en.json`; `formal/`; `proofs/`                                                                                 |
| 09 Architecture Decisions    | `specs/00N-*/research.md` (`## R<N>` entries); constitution stack table                                                                                                                                                                                                                                             |
| 10 Quality Requirements      | Constitution Principle VII (budget table), Principle III (coverage, mutation), Standards (ASVS, WCAG); `scripts/compare-budgets.sh`; Success Criteria of each `specs/00N-*/spec.md`                                                                                                                                 |
| 11 Risks and Technical Debts | `proofs/trusted-list.md` (rules not proved); open tasks of `specs/001-tasklists-tracer/tasks.md` (e.g. T142, TLS termination); `SECURITY.md`; the viewer's CDN scripts without `integrity` (research R7)                                                                                                            |
| 12 Glossary                  | The definitions at the top of each `specs/00N-*/spec.md` (e.g. "System", "Bundle") and the Key Entities sections; constitution terms (e.g. tracer, layer)                                                                                                                                                           |

## Fields (frontmatter)

| Field                     | Rule                                                                                  | Requirement    |
| ------------------------- | ------------------------------------------------------------------------------------- | -------------- |
| `type`                    | one value from the table above                                                        | FR-012         |
| `title`                   | arc42 number and name, e.g. `01 Introduction and Goals` (index entries sort by title) | FR-012         |
| `description`             | one sentence                                                                          | FR-011, FR-012 |
| `sources[]`               | `id` (stable key), `resource` (repository path relative to the file, or URL), `title` | FR-003, FR-012 |
| `generated`               | `{ by: "<tool>/<model>", at: "<RFC 3339 UTC>" }`                                      | FR-012         |
| `verified[]`              | only `human:<id>` actors the maintainer stated                                        | FR-013         |
| `status`, `superseded_by` | only for a retired, replaced, or moved concept                                        | FR-014         |
| `tags`                    | optional list, e.g. the arc42 section numbers the concept belongs to                  | —              |
| `stale_after`             | not used (R10)                                                                        | —              |

## Relations (graph edges)

All edges are body links that end in `.md` (R7). A path field to a concept also appears as a
body link.

| From                                  | To                            | Meaning in the text                        | Requirement     |
| ------------------------------------- | ----------------------------- | ------------------------------------------ | --------------- |
| Section                               | each element it holds         | "holds"                                    | FR-002          |
| Element                               | its section                   | "part of"                                  | FR-002          |
| Building Block (level 2)              | its level-1 block             | "part of"                                  | FR-002a         |
| Building Block                        | Building Block                | "depends on" (Cargo dependency, HTTP call) | FR-016          |
| Runtime Scenario                      | each Building Block it passes | "passes"                                   | FR-016          |
| Decision                              | Principle, Feature            | "motivated by", "recorded in"              | FR-006, FR-016a |
| Building Block, Cross-cutting Concept | Decision                      | "follows"                                  | FR-016          |
| Quality Scenario                      | Building Block, Decision      | "measured on", "supported by"              | FR-016          |
| Risk                                  | element it concerns           | "concerns"                                 | FR-016          |
| Element                               | Glossary Term                 | "uses term"                                | FR-016          |
| Deprecated concept                    | replacement                   | `superseded_by` + body link                | FR-014          |

## Lifecycle

```text
(new) ──generated──▶ stable, unverified ──maintainer confirms + states id──▶ human-reviewed
   stable ──content changes──▶ unverified again (OKF §5.3: verification older than generated.at)
   stable ──retired / replaced / moved──▶ deprecated (+ superseded_by)
```

## Traceability: requirement → check

| Requirement     | Check                                                                                                                                                                                      | Kind                        |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------- |
| FR-001, FR-001a | `architecture-docs.test.ts`: 12 sections in order; no diagram fences or images                                                                                                             | automated                   |
| FR-002, FR-002a | `architecture-docs.test.ts`: types, directories; level-2 blocks only under `domain`, `api`, `repository`                                                                                   | automated                   |
| FR-003          | `architecture-docs.test.ts`: at least one source per concept; `validate.py` W108 (footnote without source)                                                                                 | automated + review (SC-002) |
| FR-004          | `architecture-docs.test.ts`: no justfile pin value and no constitution budget value in any concept; review of other values (SC-007)                                                        | automated + review          |
| FR-005          | `architecture-docs.test.ts`: each section cites at least one source of the Section sources table, or states what is missing; review (SC-001)                                               | automated + review          |
| FR-006          | `architecture-docs.test.ts`: one Decision per research `R<N>` heading and per stack row                                                                                                    | automated                   |
| FR-007          | `architecture-docs.test.ts`: no `AGENTS.md` Voice filler word outside code; review of ASD-STE100 and US spelling                                                                           | automated + review          |
| FR-008, FR-010  | `architecture-docs.test.ts`: root frontmatter keys and credit link                                                                                                                         | automated                   |
| FR-009          | `validate.py --strict`                                                                                                                                                                     | automated                   |
| FR-011          | `validate.py` (index shape) + `architecture-docs.test.ts` (each directory has `index.md` listing each file)                                                                                | automated                   |
| FR-012          | `architecture-docs.test.ts`: required fields                                                                                                                                               | automated                   |
| FR-013          | `architecture-docs.test.ts`: `verified` actors use `human:`; trust tier in `viz.html` is "unverified" for each concept, and "human-reviewed" for the fixture concept with a `human:` actor | automated                   |
| FR-014          | `validate.py` (W116 for a bad `superseded_by`) + `architecture-docs.test.ts` (mirrored body link, on the bundle and on the deprecated fixture concept)                                     | automated                   |
| FR-015          | `architecture-docs.test.ts`: skill files equal the pinned upstream list; license present                                                                                                   | automated                   |
| FR-016, FR-016a | `architecture-docs.test.ts`: one Principle per constitution principle, one Feature per spec folder; each element links to its section                                                      | automated                   |
| FR-017, FR-018  | `architecture-docs.test.ts` on the JSON in `viz.html`: nodes = concepts, edges = distinct links between different concepts, bodies, types, search fields (quickstart Q4)                   | automated + manual view     |
| FR-019          | `validate.py` W115/W120 + `architecture-docs.test.ts` repository paths; 3 planted faults (`just docs-planted`)                                                                             | automated                   |
| FR-020          | `architecture-docs.test.ts`: `git ls-files` lists no `viz.html`; `.gitignore` holds it                                                                                                     | automated                   |
| FR-021          | `architecture-docs.test.ts`: `AGENTS.md` holds the rule text, the `okf-generate` path, and the keep-text rule                                                                              | automated                   |
