---
description: "Task list for feature 006-arc42-okf-docs"
---

# Tasks: arc42 Architecture Documentation as an OKF Bundle with a Knowledge Graph

**Input**: Design documents from `/specs/006-arc42-okf-docs/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Required (constitution III). Each acceptance scenario has one automated test named
after it: `us<story>_<scenario>_…` in `ui/tests/docs/architecture-docs.test.ts`, or a planted
patch whose header names the scenario (US4 #1–#3). Each test is written first and fails on the
missing or incomplete bundle. FR-003, FR-004, and FR-007 also need review steps
([quickstart.md](quickstart.md) Q3, T064).

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US4)

## Path Conventions

Bundle in `docs/architecture/` ([contracts/bundle-layout.md](contracts/bundle-layout.md)),
recipes in `justfile` ([contracts/docs-check.md](contracts/docs-check.md)), documentation checks
in `ui/tests/docs/` (Vitest, config `ui/vitest.docs.config.ts`, run only by `just docs-check`),
the planted-check script test in `ui/tests/repo/` (`just repo-checks`), planted patches in
`tests/docs-planted/`. Start each shell with
`export PATH="$HOME/.cargo/bin:$PATH" DOCKER_HOST=unix:///run/user/1000/docker.sock`. Build
output goes to `target/` and `.cache/` on disk, never `/tmp`.

**Rules for every concept task** (research R10): write it through the `okf-generate` procedure
once the skill is copied (T032); before that (US1), follow the same rules by hand from
[contracts/bundle-layout.md](contracts/bundle-layout.md). Set `generated.by` to
`claude-code/<model id>` and `generated.at` to the current UTC time; give each concept `data-model.md` Concept.type, Concept.title, Concept.description,
Concept.sources, and Concept.generated; add no `data-model.md` Concept.verified and no
`data-model.md` Concept.stale_after. Cite only sources that support the
claim; link to a value, never copy it (FR-004); write ASD-STE100 US English (FR-007). Do not
commit, push, or merge without the maintainer's word.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: the reader that every check uses.

- [x] T001 Create `ui/vitest.docs.config.ts` (node environment, include `tests/docs/**/*.test.ts`)
      and `ui/tests/docs/architecture-docs.test.ts` with helpers only: list the `.md` files under
      a bundle root; split frontmatter (first line `---`, next `---`) and parse it with the `yaml`
      package; extract body links that are `[text](target)` and not images, outside code fences
      (the rule of `validate.py` `LINK_RE`, research R5); resolve a target with OKF §6 (URL,
      leading `/` from the bundle root, else from the file's directory) and classify it as
      concept, bundle file, repository file (outside the bundle), or URL. The lister throws if the bundle
      root is missing or holds no concept, so no test passes on an empty bundle. Name constants (no
      magic numbers, ESLint). `npm run lint`, `npm run check`, and `npm run knip` pass in `ui/`;
      if Knip reports the new config, add it to `ui/knip.jsonc`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: none. Constitution I: Foundational holds only what P1 needs, and T001 is all of it.
The skills, validator, and viewer come with the stories that first need them (US2, US3).

---

## Phase 3: User Story 1 - Read the architecture in arc42 order (Priority: P1) 🎯 MVP

**Goal**: the root index and the 12 arc42 section concepts, each claim sourced, checked in
gate 1.

**Independent Test**: `just docs-check` passes; quickstart Q2 (12 sections in order) and the
section part of Q3.

### Tests for User Story 1 ⚠️

> Write these tests FIRST, ensure they FAIL before implementation. All in
> `ui/tests/docs/architecture-docs.test.ts`.

- [x] T002 [US1] Test `us1_01_root_leads_to_12_sections_in_arc42_order` (US1 #1, FR-001): the
      body of `docs/architecture/index.md` links only directory indexes, one of them
      `sections/index.md`; that index has the heading `# arc42 Section` and links `01-…` to `12-…` in
      order, with the file names of [contracts/bundle-layout.md](contracts/bundle-layout.md#tree),
      each as a `*` entry with a one-line summary (form of the OKF sample bundles)
- [x] T003 [US1] Test `us1_02_each_statement_names_an_existing_source` (US1 #2, FR-003, FR-012,
      FR-019): each concept has `data-model.md` Concept.type, Concept.title, Concept.description,
      Concept.sources (one or more, each with `id`, `resource`, `title`), Concept.generated (`by`,
      `at`); each source `resource` and each body link that resolves outside the bundle names an
      existing repository file; each footnote label equals a `sources[].id`
- [x] T004 [US1] Test `us1_03_values_are_linked_not_copied` (US1 #3, FR-004): no concept contains
      the quoted value of a `justfile` line `<name> := "<value>"` whose value has a digit, and no
      concept contains a budget cell of the constitution Principle VII table (e.g. `≤ 25 MB`).
      The test reads both files, so it follows them when they change
- [x] T005 [US1] Test `us1_04_a_section_without_a_source_says_what_is_missing` (US1 #4, FR-005):
      each section concept cites at least one source of its row in `data-model.md` "Section
      sources", or contains "No source in the repository describes"
- [x] T006 [US1] Test `us1_05_views_use_tables_and_lists_no_diagrams` (US1 #5, FR-001a): no
      `mermaid` or `plantuml` fence and no image in any concept
- [x] T007 [US1] Test `us1_06_root_credits_arc42` (US1 #6, FR-008): the root frontmatter key
      `x-tasklists-structure` has `source: https://github.com/arc42/arc42-template` and
      `license: CC-BY-SA-4.0` (OKF §4.1 extension key)
- [x] T008 [US1] Test `us1_07_prose_has_no_filler_words` (US1 #7, FR-007): read the quoted words
      of the `AGENTS.md` Voice line "Do not hedge or add filler"; no concept contains one of them
      as a whole word outside code spans and code fences
- [x] T009 [US1] Run `cd ui && npx vitest run --config vitest.docs.config.ts`; confirm T002–T008
      fail because `docs/architecture/` is missing; record the output in this task.
      Result 2026-12-08: 7 of 7 failed with "bundle root docs/architecture does not exist"

### Implementation for User Story 1

- [x] T010 [US1] Add to `justfile`: the variable `docs_bundle := "docs/architecture"` and the
      recipe `docs-check` with its Vitest step (`cd ui && npx vitest run --config
vitest.docs.config.ts`; step 3 of [contracts/docs-check.md](contracts/docs-check.md#recipes));
      call `just docs-check` from `lint`
- [x] T011 [US1] Write `docs/architecture/index.md`: frontmatter `data-model.md`
      Bundle.okf_version, Bundle.title, Bundle.description (scope, then "Use it for …"),
      Bundle.license; the arc42 credit as the frontmatter key `x-tasklists-structure` (arc42
      template, `CC-BY-SA-4.0`, structure only, research R10); a body with only `# Subdirectories`
      and the `sections` entry (form of the OKF sample bundles). Write `docs/architecture/log.md`
      (OKF §9, first entry)
- [x] T012 [US1] Write `docs/architecture/sections/index.md` (OKF §8, no frontmatter; heading
      `# arc42 Section`; one `* [<title>](<file>) - <description>` entry per section, sorted by
      title, as `src/reference_agent/bundle/index.py` writes it)
- [x] T013 [P] [US1] Write `docs/architecture/sections/01-introduction-and-goals.md` from its row
      in `data-model.md` "Section sources" (purpose and scope, quality goals, stakeholders)
- [x] T014 [P] [US1] Write `docs/architecture/sections/02-architecture-constraints.md` from its
      row (constraints as a table: constraint, source)
- [x] T015 [P] [US1] Write `docs/architecture/sections/03-context-and-scope.md` from its row
      (business and technical context tables: neighbor, direction, data; FR-001a)
- [x] T016 [P] [US1] Write `docs/architecture/sections/04-solution-strategy.md` from its row
- [x] T017 [P] [US1] Write `docs/architecture/sections/05-building-block-view.md` from its row
      (level-1 overview table; links to block concepts come in T048)
- [x] T018 [P] [US1] Write `docs/architecture/sections/06-runtime-view.md` from its row
- [x] T019 [P] [US1] Write `docs/architecture/sections/07-deployment-view.md` from its row
- [x] T020 [P] [US1] Write `docs/architecture/sections/08-cross-cutting-concepts.md` from its row
- [x] T021 [P] [US1] Write `docs/architecture/sections/09-architecture-decisions.md` from its row
- [x] T022 [P] [US1] Write `docs/architecture/sections/10-quality-requirements.md` from its row
      (link each budget to its definition in the constitution, never copy it; FR-004)
- [x] T023 [P] [US1] Write `docs/architecture/sections/11-risks-and-technical-debts.md` from its
      row
- [x] T024 [P] [US1] Write `docs/architecture/sections/12-glossary.md` from its row
- [x] T025 [US1] Run `just docs-check`; T002–T008 pass. Do quickstart Q2; record the result.
      Result 2026-12-08: `just docs-check` 7 of 7 passed. Q2: the root index lists sections 01–12
      with the arc42 names, in order, each with a one-line summary; sections 01, 07, 10, 11 state
      what no source describes (FR-005)
      Result 2026-12-08 (official form): `just docs-check` 7 of 7 passed; the root lists only
      `sections`; `sections/index.md` lists sections 01–12 in order; `validate.py --strict`: 0
      findings

**Checkpoint**: US1 works on its own: a reader goes root → section → source; gate 1 checks it.

---

## Phase 4: User Story 2 - Agents read and update the documentation as an OKF bundle (Priority: P2)

**Goal**: the OKF skills in the repository, the conformance check, and every element,
principle, and feature concept.

**Independent Test**: `just docs-check` passes with the validator step; quickstart Q1 and Q6.

### Tests for User Story 2 ⚠️

> All tests in `ui/tests/docs/architecture-docs.test.ts`; write them in sequence (one file).

- [x] T026 [US2] Tests `us2_01_bundle_conforms_to_okf_v0_3` (US2 #1, FR-009: the report file
      `target/docs-check/validate.txt` that the validator step writes says "The bundle is
      conformant." with 0 warnings), `us2_02_root_has_version_title_scope_license_and_index`
      (US2 #2, FR-010, FR-011: root frontmatter has `data-model.md` Bundle.okf_version `"0.3"`,
      Bundle.title, Bundle.description, Bundle.license `LicenseRef-Proprietary`; each directory
      has an `index.md` without frontmatter that lists each concept and subdirectory, and the
      root lists each top directory), `us2_03_each_concept_has_type_title_description_sources_generated`
      (US2 #3, FR-012: each type of the `data-model.md` "Concept types" table has at least one
      concept; each concept has the fields of T003; each description is one line that ends with
      its only period)
- [x] T027 [US2] Tests `us2_04_unconfirmed_concept_is_unverified` and
      `us2_05_confirmed_concept_is_human_reviewed` (US2 #4, #5, FR-013): a helper computes the
      trust tier by OKF §5.3 (only events with `at` ≥ `generated.at` count; a `human:` actor →
      human-reviewed; other actors only → machine-confirmed; none → unverified); fixture
      `unverified.md` → unverified, `reviewed.md` → human-reviewed, and the same file with its
      current event removed → unverified; each `verified` actor in the bundle starts with `human:`
- [x] T028 [US2] Tests `us2_06_okf_skills_are_the_pinned_copies` (US2 #6, FR-015:
      `.claude/skills/okf-generate/` and `.claude/skills/okf-consume/` hold exactly the files of
      OKF commit `527e81a` `skills/okf-*`, listed in the test, research R4; and
      `.claude/skills/OKF-LICENSE.md` exists) and
      `us2_07_retired_concept_is_deprecated_and_links_its_replacement` (US2 #7, FR-014: in the
      bundle and the fixture, each concept with `status: deprecated` has `superseded_by` that
      resolves to a concept and is also a body link; each `sources[].resource` that is a concept
      is also a body link, research R7)
- [x] T029 [US2] Tests `us2_08_building_blocks_follow_arc42_levels` (US2 #8, FR-002, FR-002a,
      FR-016: each concept file sits in its type's directory with the file-name rule; level-2
      blocks only under `building-blocks/domain/`, `api/`, `repository/`; each element links to
      its section, and each section links to each element of its type),
      `us2_09_each_decision_links_its_record` (US2 #9, FR-006: one `Architecture Decision` per
      `## R<N>` heading of each `specs/00N-*/research.md` and per row of the constitution stack
      table, each linking its record), `us2_10_each_principle_and_feature_has_a_concept` (US2
      #10, FR-016a: one `Constitution Principle` per `### <roman>.` heading of
      `.specify/memory/constitution.md` and one `Feature` per `specs/NNN-*` folder, each linking
      its source file)
- [x] T030 [US2] Run the Vitest file; confirm each test of T026–T029 fails (the fixture of T031 and
      the bundle concepts do not exist yet); record the output in this task
      Result 2026-12-08: 9 of 10 failed (us2_01 no validator report; us2_03 no Building Block;
      us2_04, us2_05, us2_07 no fixture; us2_06 no skill files; us2_08 no level-2 blocks; us2_09
      no `decisions/001-r1.md`; us2_10 no `principles/i-tracer-first-delivery.md`). us2_02 passed:
      the US1 root and `sections/index.md` (T011, T012) already have this form

### Implementation for User Story 2

- [x] T031 [P] [US2] Write the fixture bundle `ui/tests/docs/fixtures/lifecycle/`: a root
      `index.md` (OKF root keys) and 3 concepts: `unverified.md` (no `verified`),
      `reviewed.md` (one `verified` event by `human:fixture` at or after `generated.at`, plus one
      older `human:` event), `retired.md` (`status: deprecated`, `superseded_by` to
      `reviewed.md`, and a body link to it). The fixture parts of T027 and T029 pass
- [x] T032 [US2] Copy `skills/okf-generate/` and `skills/okf-consume/` from a clone of
      `open-knowledge-format/open-knowledge-format` at commit
      `527e81aff55992be21507e97004286789126f88c` (check `git rev-parse HEAD`) unchanged to
      `.claude/skills/okf-generate/` and `.claude/skills/okf-consume/`; copy `LICENSE.md` to
      `.claude/skills/OKF-LICENSE.md` (research R4). `us2_06` passes
- [x] T033 [US2] Add to `justfile` the pins `okf_commit`, `okf_python_image`, `okf_pyyaml`
      ([contracts/docs-check.md](contracts/docs-check.md#justfile-pins-one-place-principle-ix)),
      the recipe `docs-validate` (`.claude/skills/okf-generate/scripts/validate.py --strict` on
      `docs_bundle` in `okf_python_image`, PyYAML installed with `--require-hashes` into a folder
      inside the container, research R5; output also written to `target/docs-check/validate.txt`
      with the exit code kept), and make it step 1 of `docs-check`; `docs-check` deletes
      `target/docs-check/` before step 1, so no old report remains
- [x] T034 [US2] Run `just docs-check` on the US1 bundle; fix each validator finding in
      `docs/architecture/`
      Result 2026-12-08: `just docs-validate` on the US1 bundle: 15 files, 0 errors, 0 warnings,
      conformant; no fix needed. A copy without `type` in one section gives W120 and exit 1
- [x] T035 [P] [US2] Write `docs/architecture/principles/` (index and one concept per
      principle I–XI; one paragraph each, link to the constitution heading; FR-016a)
- [x] T036 [P] [US2] Write `docs/architecture/features/` (index and one concept per
      `specs/001-*` to `specs/006-*`; one paragraph each, link to its `spec.md`; FR-016a)
- [x] T037 [P] [US2] Write `docs/architecture/building-blocks/` level 1 (index; `api`, `domain`,
      `features`, `repository`, `testkit`, `verus-trusted`, `ui`, `database`, `image`;
      dependencies from the Cargo manifests; FR-002a)
- [x] T038 [P] [US2] Write `docs/architecture/building-blocks/domain/` level 2 (index; one
      concept per module of `crates/domain/src/`)
- [x] T039 [P] [US2] Write `docs/architecture/building-blocks/api/` level 2 (index; one concept
      per module of `crates/api/src/`, `routes/` as one module)
- [x] T040 [P] [US2] Write `docs/architecture/building-blocks/repository/` level 2 (index; one
      concept per module of `crates/repository/src/`)
- [x] T041 [P] [US2] Write `docs/architecture/runtime/` (index; one scenario per user-story path
      of `specs/001-tasklists-tracer/spec.md` and `specs/003-ui-property-tests/spec.md`, plus the
      idempotency sweep of `crates/repository/src/sweeper.rs`; each links the blocks it passes)
- [x] T042 [P] [US2] Write `docs/architecture/deployment/` (index; nodes from `compose.yaml`,
      `Dockerfile`, `.github/workflows/ci.yml`)
- [x] T043 [P] [US2] Write `docs/architecture/cross-cutting/` (index; one concept per rule that
      section 08's source row names)
- [x] T044 [P] [US2] Write `docs/architecture/decisions/` (index; `<feature>-r<N>.md` for each
      research entry of 001–006, `stack-<concern>.md` for each constitution stack row; each links
      its record, its principles, and its feature; FR-006)
- [x] T045 [P] [US2] Write `docs/architecture/quality/` (index; one scenario per budget row and
      per quality standard; link the definition, never copy the value; FR-004)
- [x] T046 [P] [US2] Write `docs/architecture/risks/` (index; trusted-list rules, open 001
      task T142, the viewer's CDN scripts without `integrity` per research R7)
- [x] T047 [P] [US2] Write `docs/architecture/glossary/` (index; one term per definition at the
      top of each `specs/00N-*/spec.md` and constitution term; each links its definition)
- [x] T048 [US2] Update the 12 section concepts in `docs/architecture/sections/` to link each
      element of their type, and the root `docs/architecture/index.md` to list each directory. If
      a concept moved during US2: leave a concept at the old path with `data-model.md`
      Concept.status `deprecated` and `data-model.md` Concept.superseded_by plus a body link
      (FR-014). Add a `docs/architecture/log.md` entry. The directory list includes `sections/` (analysis O2)
- [x] T049 [US2] Run `just docs-check`; validator and T002–T008, T026–T029 pass. Do quickstart
      Q1 and Q6 (SC-004); record the results
      Result 2026-12-08: `just docs-check`: `validate.py --strict` 260 files, 0 errors, 0 warnings,
      conformant; Vitest 17 of 17 passed (US1 7, US2 10); 244 concepts. Q1: pass. Q6 (agent with only
      the bundle and `okf-consume`, 2 index levels): Q1, Q3, Q5 matched the repository with concepts,
      sources, tier "unverified", no staleness; Q2 and Q4 not answered, because `decisions/001-r9.md`
      left out the generated client and `principles/x-build-time-compilation.md` left out the
      no-commit rule. Both concepts now state them (sources: research 001 R9, constitution X), and the
      `decisions/` and `principles/` index lines name them
      Q6 repeated 2026-12-08 with a new agent (only `docs/architecture/` and `okf-consume`; 2 index
      levels, 3 for Q1): 4 of 5 match the repository, each with concepts, sources, tier
      "unverified", no staleness. Q1 `building-blocks/repository/pg_task_list_repository.md`; Q2
      `decisions/001-r9.md`; Q4 `principles/x-build-time-compilation.md`; Q5
      `features/005-verus-pilot.md`. Q3 partial: `quality/image-size.md` is correct, but
      `quality/performance-regression.md` says each budget-table metric is compared with `main`,
      so the agent said gate 9 compares the image size. `just perf` compares only the k6, UI, and
      Lighthouse metrics; the image size is checked against its budget only (`justfile`
      `image_budget_bytes`). Fixed: `quality/performance-regression.md` lists the compared metrics,
      `quality/image-size.md` no longer claims a `main` comparison, new risk
      `risks/image-size-not-compared.md` (section 11, log). `just docs-check`: 261 files conformant,
      23 of 23 passed. Q6 repeated with a third new agent: 5 of 5 match the repository, each with
      concepts, sources, tier "unverified", no staleness (SC-004 met)

**Checkpoint**: US1 and US2 work: an agent answers from the bundle with sources and trust tier.

---

## Phase 5: User Story 3 - Explore the architecture as a knowledge graph (Priority: P3)

**Goal**: the graph view, generated on demand and in CI.

**Independent Test**: `just docs-graph` writes `viz.html` with one node per concept; quickstart
Q4.

### Tests for User Story 3 ⚠️

- [x] T050 [US3] Tests in `ui/tests/docs/architecture-docs.test.ts` on the JSON after
      `window.BUNDLE =` in `docs/architecture/viz.html` (keys `nodes`, `edges`, `bodies`,
      `types`, from the viewer's `generator.py`): `us3_01_each_concept_is_one_node_with_its_type`
      (US3 #1, FR-017, SC-005: node ids equal the concept ids; each node `type` equals the
      concept's type), `us3_02_selected_node_has_frontmatter_text_and_links` (US3 #2: node keys
      `type`, `description`, `tags`, `status`, `generated`, `verified`, `sources` equal the
      frontmatter values, and `label` equals `title`; `bodies[id]` equals the body; edges equal the distinct body links
      between two different concepts, so outgoing links and backlinks match),
      `us3_03_nodes_carry_search_and_filter_fields` (US3 #3: each node has `label` = title, `id`,
      `tags`, and `type`, the fields that `viz.js` search and the type filter read),
      `us3_04_visualize_writes_one_html_file_in_the_bundle_root` (US3 #4, FR-018: `viz.html` is
      the only `.html` file in `docs/architecture/`; each node `trust_tier` equals the T027 helper; in `target/docs-graph/lifecycle-viz.html` the fixture tiers are unverified and
      human-reviewed). Run them; confirm they fail (no file)
      Result 2026-12-08: 4 of 4 failed ("docs/architecture/viz.html does not exist";
      us3_04 found no `.html` file)

### Implementation for User Story 3

- [x] T051 [US3] Add the recipe `docs-graph` to `justfile`: clone the OKF repository into
      `.cache/okf/<okf_commit>/` if missing and check `HEAD`; in `okf_python_image`, install the
      hash-pinned PyYAML and call `reference_agent.viewer.generate_visualization` on
      `docs_bundle` (output `docs/architecture/viz.html`) and on
      `ui/tests/docs/fixtures/lifecycle/` (output `target/docs-graph/lifecycle-viz.html`); print the counts (research R7). Until T056 (US4), `git status` shows `viz.html` as untracked; do not
      commit it. Make `docs-check` call it as step 2, before the Vitest step
- [x] T052 [US3] In `.github/workflows/ci.yml` job `lint`, after the `just lint` step, upload
      `docs/architecture/viz.html` as the artifact `architecture-graph` with the
      `actions/upload-artifact` pin the workflow already uses; `just actionlint`, `just zizmor`,
      and `ui/tests/repo/workflow-invariants.test.ts` pass
- [x] T053 [US3] Run `just docs-check`; T050 passes. Do quickstart Q4 in a browser; record the
      result
      Result 2026-12-08: `just docs-check` 21 of 21 passed; `just docs-graph` printed 244 concepts,
      1352 edges (244 files with `type:`); the fixture page 3 concepts, 1 edge. Q4 in headless
      Chromium (Playwright, network on): the page shows 244 nodes and 1352 edges, no page error.
      Quality Scenario `quality/idle-memory`: the panel shows type, title, description, generated,
      4 sources, the body with 11 links, and 1 backlink (section 10). Search "idempotency" → 3 nodes
      (search reads label, id, and tags only; no Architecture Decision matches). Type filter
      `Architecture Decision` → 93 nodes: the viewer applies the last control only, so search and
      filter do not combine (`viz.js`)

**Checkpoint**: US1–US3 work; the graph shows every concept and link.

---

## Phase 6: User Story 4 - The documentation does not drift from the code (Priority: P4)

**Goal**: planted faults prove the check; no committed graph; the pre-commit hook and the
`AGENTS.md` rule.

**Independent Test**: `just docs-planted` rejects 3 of 3 patches; quickstart Q5 and Q8.

### Tests for User Story 4 ⚠️

- [x] T054 [P] [US4] Test `ui/tests/repo/docs-planted-check.test.ts` for
      `scripts/docs-planted-check.sh`, with the pattern of `ui/tests/repo/ui-planted-check.test.ts`:
      create a linked worktree per case, change it, run the script there, check the exit code,
      remove the worktree in `afterEach`, and name the run timeout as a constant. Cases: no change
      → 0 (missed); a concept loses `type` → 1 (caught); `.claude/skills/okf-generate/scripts/validate.py`
      deleted → 2 (could not run) ([contracts/docs-check.md](contracts/docs-check.md#scriptsdocs-planted-checksh)).
      Run it; confirm it fails (no script)
      Result 2026-12-08: 3 of 3 failed (no script). Worktrees go to `target/docs-planted-test/`, not
      `/tmp`; after T057, 3 of 3 passed in 23 s
- [x] T055 [P] [US4] Tests in `ui/tests/docs/architecture-docs.test.ts`:
      `us4_04_a_committed_graph_view_fails_the_check` (US4 #4, FR-020: `git ls-files` lists no
      `viz.html` under `docs/architecture/`, and `git check-ignore` matches
      `docs/architecture/viz.html`; the failure message names the file) and
      `us4_05_agents_md_holds_the_drift_rule` (US4 #5, FR-021: `AGENTS.md` contains "If a change
      alters an element that a concept describes: update that concept in the same change",
      names `.claude/skills/okf-generate`, and states that an agent keeps the text and
      frontmatter keys it did not write). Run them; confirm both fail (`viz.html` is not yet ignored; `AGENTS.md` has no rule)
      Result 2026-12-08: 2 of 2 failed for those reasons

### Implementation for User Story 4

- [x] T056 [US4] Add `docs/architecture/viz.html` to `.gitignore` (Principle X, FR-020). `us4_04` passes
- [x] T057 [US4] Write `scripts/docs-planted-check.sh` per the contract (copy `ui/node_modules`
      into a linked worktree once, as `scripts/ui-planted-check.sh` does; run the `docs-check`
      steps one by one: validator exit 1 → 1; validator exit 2, Docker, or fetch failure → 2; Vitest
      with `--reporter=json --outputFile=target/docs-check/vitest.json`: failed tests > 0 → 1, a
      failed run with 0 failed tests (load error) → 2; all pass → 0). T054 passes; `just shellcheck` passes
- [x] T058 [P] [US4] Write `tests/docs-planted/d1-broken-link.patch`,
      `d2-missing-source.patch`, `d3-no-type.patch` as `git diff` output against the bundle; each
      header line names its scenario: d1 `US4 #1, FR-019` (a concept links to a concept file that does
      not exist), d2 `US4 #2, FR-019` (a source names a repository path that does not exist), d3
      `US4 #3, FR-019` (a concept loses its `type`)
- [x] T059 [US4] Add the recipe `docs-planted` to `justfile`
      (`scripts/check-planted-bugs.sh` with `PLANTED_DIR=tests/docs-planted`,
      `PROOF_CMD=scripts/docs-planted-check.sh`) and call it from `lint` after `docs-check`. Run
      it: 3 of 3 rejected (quickstart Q5, SC-006)
      Result 2026-12-08: 3 of 3 rejected in 13 s: d1 by `validate.py` W115, d2 by `us1_02`, d3 by
      `validate.py` W120. The script also copies the main worktree `.cache/okf/`, so a planted run
      does not fetch OKF again
- [x] T060 [P] [US4] Add to `lefthook.yml` a pre-commit command `docs-check` with glob
      `docs/architecture/**` that runs `just docs-check` (research R9)
- [x] T061 [US4] Update `AGENTS.md`: the FR-021 rule, the `okf-generate` path, and the keep-text
      rule (Workflow section); the paths of the two OKF skills; a row "OKF validator +
      architecture-docs test" in the static analyzer table; a CI line for the
      `architecture-graph` artifact and for `just docs-check` and `just docs-planted` in gate 1.
      T055 passes
      Result 2026-12-08: `just docs-check` 23 of 23 passed; `just repo-checks` 60 of 60. Q8: one
      line, naming `okf-generate`. `lefthook run pre-commit --command docs-check` on a bundle file
      ran `just docs-check` and passed

**Checkpoint**: all four stories work; faults and drift fail at merge time.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [x] T062 Measure `just docs-check` warm (3 runs); record the times in `research.md` R9 against
      the plan target (under 30 s)
- [x] T063 Run `just lint`; it passes
- [x] T064 Maintainer review: quickstart Q3 (SC-002: 30 claims; SC-007: no copied values),
      Q7 (SC-003: a new contributor), and the language of 10 concepts against ASD-STE100 and US
      spelling (FR-007); record the results in this task
      - 2026-12-08 agent review (claude-code/claude-opus-5-5); maintainer confirmation pending.
        Result: NOT PASSED. T064 stays open.
      - Q3 claims: 29/30 supported (2 per section, plus concepts). Failure:
        `docs/architecture/sections/01-introduction-and-goals.md:55` cites spec 005 for "a
        machine-checked proof of the domain rules"; spec 005 covers the static-path rules of `api`
        (the domain proofs are spec 002).
      - Q3 copied values (SC-007): FAIL. Defined elsewhere, copied here:
        `412`/`428` (`sections/08-cross-cutting-concepts.md:56`,
        `cross-cutting/optimistic-concurrency.md:21`; defined in constitution line 136);
        `scram-sha-256` (`deployment/db-service.md:26`; defined in `compose.yaml` line 89);
        "about 200 concepts" (`decisions/006-r3.md:15`; the bundle has 261 files). Not
        copied: budgets, versions, paths. The `201` code (`sections/06-runtime-view.md:54,66`)
        is borderline.
      - Q7 (SC-003): structure PASS. Each of the 5 Q6 answers is 2 index levels from the root
        (e.g. `building-blocks/repository.md`, `decisions/001-r9.md`, `quality/image-size.md`,
        `principles/x-build-time-compilation.md`, `features/005-verus-pilot.md`). The 5-minute
        time per answer is not measurable by an agent: a new contributor MUST run it.
        Unclear: `decisions/index.md` lists 94 entries in one flat list.
      - Language (FR-007), 10 concepts: US spelling PASS (0 British spellings in the bundle).
        ASD-STE100 PARTIAL: sentences over 25 words in `decisions/001-r9.md:4,18`,
        `runtime/add-a-task.md:39`, `deployment/db-service.md:28`; 86 such sentences in 24
        files bundle-wide; passive voice in `decisions/001-r9.md:4` (frontmatter description).
      - Fixes 2026-12-08 (maintainer decision: fix the Q3 findings; long sentences → T074):
        section 01 cites spec 002; `412`/`428` and `scram-sha-256` replaced with links;
        the concept estimate removed from `decisions/006-r3.md`; `201` kept (borderline).
      - Q7 timed 2026-12-08 by a fresh agent as the new contributor (start: root `index.md`,
        links only, no search): 5 of 5 answers match the repository; 2–9 s each; 1 index level
        each (`building-blocks/`, `decisions/`, `quality/`, `principles/`, `features/`).
        Notes: `building-blocks/image.md` lists no quality scenarios that measure it;
        `principles/index.md` sorts Roman numerals as text (IX before V). An agent reads faster
        than a person: the maintainer decides if this stands for SC-003.
      - 2026-12-08 maintainer: "T064 done". Review closed; language rewrite continues in T074.
- [x] T065 After the maintainer pushes the branch (their explicit word only): read gate 1 of the
      pull-request run; confirm `just docs-check` and `just docs-planted` ran and the
      `architecture-graph` artifact exists; record the run id in this task
      Result 2026-12-08: PR #8, run 48057117139, gate 1 passed: validate.py conformant (261 files),
      d1–d3 rejected, artifact `architecture-graph` uploaded. Gates 2–3 failed: `npm test` also ran
      `tests/docs/` (jsdom); `ui/vitest.config.ts` now excludes `tests/docs/**` (Path Conventions).

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none
- **Foundational (Phase 2)**: empty
- **US1 (Phase 3)**: after T001
- **US2 (Phase 4)**: after US1 (the sections it links to, T048; the validator runs on them, T034)
- **US3 (Phase 5)**: after US1; best after US2 (a graph of 12 nodes shows little); T050 uses the
  T027 helper and the T031 fixture
- **US4 (Phase 6)**: after US2 (T054 needs the validator; patches change US1 and US2 files);
  T061 any time after T055
- **Polish (Phase 7)**: after all stories

### Within Each User Story

- Tests first; they fail; then implementation; the story's last task runs the checks
- In US2: T032–T034 before the concept tasks; T048 after T035–T047

### Parallel Opportunities

- US1: T013–T024 (one file each)
- US2: T031 with T032 (different files); T035–T047 (one directory each)
- US4: T054, T055, T058, T060

---

## Parallel Example: User Story 2

```bash
# After T032–T034, one agent per directory, each through okf-generate:
Task: "T035 principles/"   Task: "T036 features/"     Task: "T037 building-blocks/ level 1"
Task: "T038 domain/"       Task: "T039 api/"          Task: "T040 repository/"
Task: "T041 runtime/"      Task: "T042 deployment/"   Task: "T043 cross-cutting/"
Task: "T044 decisions/"    Task: "T045 quality/"      Task: "T046 risks/"   Task: "T047 glossary/"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. T001, then T002–T009 (tests fail)
2. T010–T025: root index, 12 sections, the check in `just lint`
3. **STOP and VALIDATE**: quickstart Q2; review a sample of section claims

### Incremental Delivery

1. US1 → arc42 sections readable and checked (MVP)
2. US2 → OKF conformance, skills, about 200 concepts
3. US3 → graph view and CI artifact
4. US4 → planted faults, no committed graph, pre-commit hook, `AGENTS.md` rule

---

## Notes

- [P] tasks = different files, no dependencies
- Concept tasks follow the rules above the phases; the validator and the Vitest file decide
- Commit after each phase only on the maintainer's word

---

## Phase 8: Convergence

- [x] T066 Correct the wrong claims in `docs/architecture/sections/05-building-block-view.md`: Principle IV names five layers, and the UI is one of them (constitution IV); `scripts/check-layers.sh` checks `testkit` only for the four backend layer crates, not every crate, per FR-003, US1/AC2 (contradicts)
- [x] T067 Correct the wrong claims in `docs/architecture/sections/11-risks-and-technical-debts.md` (T142 is an open task in `specs/001-tasklists-tracer/tasks.md`, so a task exists; TLS termination is not done) and `docs/architecture/sections/12-glossary.md` (Remembered List keeps when the list was last created or opened, `specs/001-tasklists-tracer/spec.md` Key Entities) per FR-003, US1/AC2 (contradicts)
- [x] T068 Cite a source that supports each claim, or remove the claim, in sections 05, 06, 08: "forward-only migrations" (cite the constitution stack rule, not the migrations folder); the UI sends an `Idempotency-Key` (cite `crates/api/src/extract.rs` and the UI code that sends it); "documentation links to a value" (Principle IX does not say this; cite spec 006 FR-004 or remove); "each statement rejects at least one planted bug" (Principle XI states a MUST rule; write it as a rule) per FR-003, US1/AC2 (partial)
- [x] T069 Cite a source that supports each claim, or remove the claim, in sections 09, 10, 11: the statement that decision concepts are not in the bundle yet (no source; remove); the Security row check "open gaps in section 11" (no source); the single vulnerability-report channel listed as a risk (`SECURITY.md` does not call it a risk) per FR-003, US1/AC2 (partial)
- [x] T070 Replace copied values with links to their definitions: the ASVS and WCAG versions and "zero `axe-core` violations" in sections 01, 08, 10 (constitution "Technology Stack & Engineering Standards"); "HIGH and CRITICAL only" and "monthly review" in section 11 (`SECURITY.md`) per FR-004, US1/AC3 (partial)
- [x] T071 Replace the API paths (`/api/v1`, `/metrics`, `/health/live`, `/health/ready`) in sections 03 and 04 with links to their definitions (`openapi/openapi.yaml`, constitution Principles VI and VIII) per FR-004, US1/AC3 (partial)
- [x] T072 In `docs/architecture/index.md`, link the arc42 credit to its record (spec 006 FR-008, research R10) instead of an uncited commit hash; keep the template link and the license name; write the credit and the log link as OKF §8 entries (analysis O1) per FR-003, FR-008 (partial)
- [x] T073 Run `just docs-check`; re-check each claim that T066–T072 changed against its source; record the result in this task per SC-002, US1/AC2 (partial).
      Result 2026-12-08: `just docs-check` 7 of 7 passed; `validate.py --strict`: 15 files, 0 errors,
      0 warnings, conformant. Each changed claim re-read against its source (constitution IV, XI, VIII,
      stack table, Standards; `scripts/check-layers.sh`; 001 T142 and Key Entities; `ui/src/lib/api/client.ts`;
      `crates/api/src/extract.rs`; spec 006 FR-004; `SECURITY.md`; `openapi/openapi.yaml`; research R10)
- [x] T074 Shorten each sentence over 25 words in `docs/architecture/` (86 sentences in 24 files on
      2026-12-08, T064) to ASD-STE100 length, through `okf-generate`; keep each claim and its
      footnote; run `just docs-check` per FR-007 (partial)
      Result 2026-12-08: 27 sentences over 25 words in 20 files before (89 in 22 files if "Title - description" lines count the title; counter counts body sentences, table cells,
      and `description`; code spans = 1 word; list entries count their description only), 0 after; 20 files
      changed. `just docs-check` passed (validate.py --strict, graph view, 23 docs tests); `just docs-planted`:
      d1, d2, d3 rejected (no patch regenerated)
      Redo 2026-12-08 (maintainer): the first pass only reworded to just under 25 words. New target:
      body sentences at most 20 words (aim 15–20); each `description` one fact, at most 15 words,
      other facts move to the body; index and section entries copy the new descriptions.
      Before: 154 sentences over 20 words in 71 files; 117 of 246 descriptions over 15 words.
      Result 2026-12-08: 0 sentences over 20 words; descriptions avg 11.9 words, 0 over 15 except
      the root `index.md` (scope and use, kept per `okf-generate` step 7.5); 90th-percentile
      sentence 17 → 14 words. 4 agents by directory, then index and section entries synced (230).
      Planted patches d2, d3 regenerated. `just lint` passed (docs-check conformant, 23 tests; d1–d3 rejected).
