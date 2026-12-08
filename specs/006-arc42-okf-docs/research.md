# Research: arc42 Architecture Documentation as an OKF Bundle with a Knowledge Graph

Phase 0 of [plan.md](plan.md). Each entry gives the decision, the evidence, and the alternatives.
Spike work ran on 2026-12-08 under `target/okf-src/` (gitignored).

## R1. OKF version and source

- **Decision**: OKF v0.3, from `open-knowledge-format/open-knowledge-format` at commit
  `527e81aff55992be21507e97004286789126f88c` (2026-11-18). Every tool and skill comes from that
  one commit.
- **Evidence**:
  - The repository the owner gave, `GoogleCloudPlatform/open-knowledge-format` (`8a8ff87`),
    says in its README: "This repository is deprecated. OKF development has moved to
    open-knowledge-format/open-knowledge-format, which has the latest spec (v0.3)".
  - The skills of the new repository carry `publisher: google` and `license: Apache-2.0`
    (`skills/okf-generate/SKILL.md`, `skills/okf-consume/SKILL.md`).
- **Alternatives**: v0.2 from the deprecated repository (no longer updated; its skills target
  v0.3 anyway).

## R2. Bundle location, metadata, and CI gate

- **Decision**: the bundle root is `docs/architecture/`. The root `index.md` has
  `okf_version: "0.3"`, `title`, `description`, and `license: LicenseRef-Proprietary`.
- **Evidence**:
  - `docs/` exists (`docs/pilot/`), is outside the image build context (`.dockerignore`:
    `docs/`), and is not "code" for the CI path filter (`.github/ci-paths.yml`: `!docs/**`). A
    docs-only pull request runs gate 1 only.
  - Gate 1 (`lint` job) has no `if:` condition in `.github/workflows/ci.yml`, so it runs on
    every pull request. A code change that breaks a source path (FR-019) also runs gate 1.
  - The workspace license is `LicenseRef-Proprietary` (`Cargo.toml` line 16); the validator
    accepts SPDX expressions with `LicenseRef-` (`validate.py`, `SPDX_RE`).
- **Alternatives**: a root-level `architecture/` folder (new top-level folder, and the path
  filter would count it as code); `specs/` (mixes feature artifacts with the product's
  documentation).

## R3. Concepts, types, and size

- **Decision**: one concept per arc42 section, element, constitution principle, and feature, in
  one directory per kind ([data-model.md](data-model.md)). Type names are fixed in the data
  model; agents reuse them (`okf-generate` step 3.2).
- **Evidence**: OKF has no type registry; consumers accept any type (SPEC §4.1). Size estimate
  from the repository: 12 sections; 9 level-1 and about 25 level-2 building blocks (`api` 13
  files and `routes/`, `domain` 8, `repository` 4; clarification Q5); 63 research decisions
  (`specs/00[1-5]-*/research.md`: 14, 11, 11, 17, 10) plus the stack rows of the constitution;
  11 principles; 6 features. About 200 concepts in total.
- **Alternatives**: one concept per section only (no graph; rejected by clarification Q1).

## R4. OKF agent skills in the repository (FR-015)

- **Decision**: copy `skills/okf-generate/` and `skills/okf-consume/` from commit `527e81a`
  unchanged to `.claude/skills/okf-generate/` and `.claude/skills/okf-consume/`, with the
  Apache-2.0 license text (`LICENSE.md` of the OKF repository) next to them. `AGENTS.md` names
  both paths, so every agent finds them.
- **Evidence**:
  - Claude Code reads project skills from `.claude/skills/<name>/SKILL.md`; the Spec Kit skills
    of this repository live there.
  - The skills hold two Python scripts: `okf-generate/scripts/validate.py` (the conformance
    check, R5) and `okf-consume/scripts/scan.py` (optional: `okf-consume` step 2 offers index
    files as the other method).
  - The plugin manifests (`skills/.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`)
    install the skills as a plugin from the OKF repository; a copy in the repository keeps the
    version fixed and needs no network.
- **Project rule**: no Python except tool-mandated Python. Both scripts are part of the skills
  the owner chose (clarification on FR-015, answer B); `validate.py` is the check of R5;
  `scan.py` is copied but no recipe runs it.
- **Alternatives**: install as a plugin (version not pinned in the repository); copy without
  `scripts/` (changes the upstream skill; `okf-generate` step 8 runs `validate.py`).

## R5. Conformance check (FR-009, FR-019)

- **Decision**: `validate.py --strict` from the copied `okf-generate` skill, in a digest-pinned
  Python container, with PyYAML pinned by version and hash:
  - Image: `python:3.13-alpine@sha256:758d04216452bb905dc25d2c34792b88c111eb4306b754a4cabb655293fca8a5`
    (Python 3.13.18)
  - PyYAML `6.0.4`, wheel `pyyaml-6.0.4-cp313-cp313-musllinux_1_2_x86_64.whl`,
    `sha256:a56491babf0d976625807953bd192dd9de973fccb3270e77b1a795b152a26175`
- **Evidence** (spike):
  - `validate.py --strict` on the OKF sample `bundles/acme_retail`: "17 files checked: 0 errors,
    0 warnings, 0 info. The bundle is conformant.", exit 0.
  - On a copy with a concept without `type` and a broken link: `W120 not a concept: the
frontmatter has no non-empty type` and `W115 link target '../tables/nope.md' is not in the
bundle`, exit 1 with `--strict`.
  - `validate.py` treats a target outside the bundle root as external and does not check it
    (`resolve_path`, kind `external`).
  - The justfile already runs tools in digest-pinned containers (line 2: "Linters, TLC,
    Schemathesis, Playwright targets, and k6 run in digest-pinned containers"); Schemathesis is
    Python too.
- **Alternatives**: a new conformance checker in TypeScript (duplicates the OKF validator, and
  can drift from the spec).

## R6. Project checks that the OKF validator does not do

- **Decision**: one Vitest file, `ui/tests/docs/architecture-docs.test.ts`, with its own config
  `ui/vitest.docs.config.ts`, run by `just docs-check` (gate 1) after `just docs-graph`. It sits
  outside `tests/repo/`, so `just repo-checks` does not run it before the graph exists, and it
  does not run twice in `just lint`. It reads the bundle with the `yaml` package (already a
  dependency, `ui/package.json`) and checks:
  - each source path and body link that resolves outside the bundle points to an existing
    repository file (FR-019, the part `validate.py` treats as external);
  - the 12 section concepts exist, numbered 01–12, with the arc42 names, and the root index
    lists them in order (FR-001);
  - each section concept cites at least one source of its row in the data-model table "Section
    sources", or states what is missing (FR-005);
  - each concept has `type`, `title`, `description`, `sources` (at least one), and `generated`
    (FR-012; OKF makes these optional);
  - types come from the data-model list; one Principle concept per constitution principle and
    one Feature concept per `specs/NNN-*` folder (FR-016a);
  - each path field that points to a concept is also a body link (R7);
  - each `verified` actor uses the `human:` scheme (FR-013);
  - no diagram code fences (`mermaid`, `plantuml`) and no embedded images (FR-001a).
- **Evidence**: OKF makes every field except `type` optional (SPEC §4.1), so `validate.py`
  cannot require them. Repository checks of this kind already live in `ui/tests/repo/`
  (e.g. `trusted-list.test.ts`, `workflow-invariants.test.ts`).
- **Not automated**: FR-004 (no copied values) and FR-003 (each claim supported) need a reader;
  SC-002 and SC-007 are review steps in [quickstart.md](quickstart.md).

## R7. Graph view (FR-017, FR-018, FR-020)

- **Decision**: `generate_visualization` from `reference_agent.viewer` at OKF commit `527e81a`,
  in the same container as R5. `just docs-graph` fetches the OKF repository at that commit into
  `.cache/okf/<commit>/` (gitignored) and writes `docs/architecture/viz.html`. The file is
  gitignored. CI gate 1 uploads it as the artifact `architecture-graph`.
- **Evidence** (spike and source):
  - The CLI entry (`python -m reference_agent visualize`) imports `reference_agent.agent` and
    the BigQuery source (`cli.py` lines 23–26), which need `google-adk` and
    `google-cloud-bigquery` (`pyproject.toml`). The viewer module imports only the standard
    library and `reference_agent.bundle`, whose modules import only `yaml` (`document.py`) and
    the standard library. A direct call with only PyYAML wrote the acme sample:
    `{'concepts': 9, 'edges': 14, 'bytes': 45343}`.
  - Two runs gave byte-identical files. The only time-dependent value is `stale` from
    `stale_after` (`is_stale` reads the clock); this bundle sets no `stale_after` (R10).
  - Principle X: "Generated code MUST NOT be committed, except `.sqlx/`". The file is generated
    from the bundle on each run, so it cannot fall out of date. FR-020 makes the check fail
    if a change adds the file to the repository (`git ls-files`), so no committed copy can
    differ from the bundle.
  - **Viewer limits**, from `generator.py` and `templates/viz.html`:
    - Edges come only from body links whose target ends in `.md` (`_LINK_RE`); path fields
      (OKF §6.4) are not edges. Rule: each path field to a concept is also a body link (R6).
    - Node colors exist only for the BigQuery types (`_TYPE_PALETTE`); other types get one gray.
      The type shows in the type filter and in the detail panel.
    - The page loads `cytoscape@3.28.1` and `marked@12.0.0` from `cdn.jsdelivr.net` without
      `integrity` attributes. A reader needs network access, and trusts that CDN. The risk is
      recorded as a Risk concept.
- **Alternatives**: commit `viz.html` (breaks Principle X; needs a deviation in Complexity
  Tracking); a project viewer in TypeScript (rejected by the owner, clarification on FR-018).

## R8. Planted faults (SC-006)

- **Decision**: 3 patches in `tests/docs-planted/`: a broken link between concepts, a source
  path that does not exist, a concept without `type`. `just docs-planted` runs
  `scripts/check-planted-bugs.sh` with `PLANTED_DIR=tests/docs-planted` and
  `PROOF_CMD=scripts/docs-planted-check.sh`. Each patch must make `just docs-check` fail.
- **Evidence**: the runner already supports a custom check command (`PROOF_CMD`, exit 1 =
  caught, 0 = missed, other = setup error) and UI planted bugs use it
  (`scripts/ui-planted-check.sh`, which also copies `ui/node_modules` into the worktree). The
  spike in R5 shows two of the three faults fail `validate.py --strict`; the missing source path
  fails the R6 test.
- **Alternatives**: fixture bundles inside Vitest (would not run the real `validate.py`).

## R9. Gates, hooks, and agent instructions (tooling parity, FR-021)

- **Decision**:
  - `just docs-check`: `validate.py --strict` (R5), `just docs-graph` (R7), then the R6 Vitest
    file. `just lint` calls `just docs-check` and `just docs-planted`.
  - `lefthook.yml`: a pre-commit command on `docs/architecture/**` runs `just docs-check`.
  - `ci.yml` gate 1: after `just lint`, upload `docs/architecture/viz.html` as
    `architecture-graph`, with the `actions/upload-artifact` pin the workflow already uses.
  - `AGENTS.md`: the FR-021 rule; the two skill paths; a row in the static analyzer table
    (validator and Vitest file); the CI line for the graph artifact.
- **Evidence**: constitution "Tooling parity": one `just lint` in gate 1, the same checks in
  pre-commit. A change to `justfile` or `.github/` runs every gate (`ci-paths.yml`).
- **Measurement** (T062, 2026-12-08): `just docs-check` warm, 3 runs on 261 bundle Markdown
  files, WSL2, 8 CPUs: 8.88 s, 8.79 s, 8.95 s. Plan target: under 30 s. Result: met.

## R10. Authoring rules (FR-003–FR-008, FR-012–FR-014, FR-016)

- **Decision**: agents write concepts through `okf-generate` (procedure steps 1–9) with these
  project values:
  - `generated.by`: `claude-code/<model id>` for Claude Code (`okf-generate` rule 3); `at` in
    RFC 3339 UTC.
  - No `verified` entries until the maintainer confirms a concept and states their actor id
    (FR-013, `okf-generate` rule 4). No `stale_after` (`okf-generate` step 5.11: no known review
    cycle).
  - Sources: repository files as paths relative to the concept file (they resolve outside the
    bundle, so they are external and GitHub renders them as links); external documents as
    URLs. Each claim cites its source with a footnote whose label is the source `id`.
  - Links between concepts: relative paths that end in `.md` (R7). Path fields: a leading `/`
    (`okf-generate` step 4.3).
  - A value defined elsewhere (limit, budget, version pin, config default) is a link to its
    definition, never a copy (Principle IX).
  - Text: ASD-STE100, US English (`AGENTS.md` Voice).
  - Credit: the root `index.md` names the arc42 template (`arc42/arc42-template` `b062033`,
    CC BY-SA 4.0) as the source of the structure (FR-008). No arc42 help text is copied.
- **Evidence**: cited per bullet.

## R11. Formal model

- **Decision**: No formal model change.
- **Reason**: the feature adds documentation and checks; it changes no domain state, state
  transition, or concurrency rule (constitution Principle V).

## R12. Python in the project

- **Decision**: three Python files take part, all tool-mandated, all run in the pinned
  container of R5, none on the host: `validate.py` (copied, R5), `scan.py` (copied, not run,
  R4), and the OKF viewer (fetched at the pinned commit, not copied, R7). No project code is
  written in Python.
- **Evidence**: owner answers on FR-015 (B) and FR-018 (B); project rule recorded on
  2026-12-05 ("We don't use python for this project"; tool-mandated Python allowed).
