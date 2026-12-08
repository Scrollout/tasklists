---
description: "Task list for feature 006-arc42-okf-docs"
---

# Tasks: arc42 Architecture Documentation as an OKF Bundle with a Knowledge Graph

**Input**: Design documents from `/specs/006-arc42-okf-docs/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Required (constitution III). Each check in `ui/tests/repo/architecture-docs.test.ts`
is written first and fails on the missing or incomplete bundle. The OKF validator
(`validate.py --strict`) and the 3 planted faults (research R8) are standing tests. FR-003,
FR-004, and FR-007 also need review steps ([quickstart.md](quickstart.md) Q3).

**Organization**: Tasks are grouped by user story; each story is an independent increment.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US4)

## Path Conventions

Bundle in `docs/architecture/` ([contracts/bundle-layout.md](contracts/bundle-layout.md)),
recipes in `justfile` ([contracts/docs-check.md](contracts/docs-check.md)), repository checks in
`ui/tests/repo/` (Vitest, `just repo-checks`), planted patches in `tests/docs-planted/`. Start
each shell with `export PATH="$HOME/.cargo/bin:$PATH" DOCKER_HOST=unix:///run/user/1000/docker.sock`.
Build output goes to `target/` and `.cache/` on disk, never `/tmp`.

**Rules for every concept task** (research R10): write it through the `okf-generate` procedure
once the skill is copied (T027); before that (US1), follow the same rules by hand from
[contracts/bundle-layout.md](contracts/bundle-layout.md). Set `generated.by` to
`claude-code/<model id>` and `generated.at` to the current UTC time; add no `verified`
(`data-model.md` Concept.verified) and no `stale_after`. Cite only sources that support the
claim; link to a value, never copy it (FR-004); write ASD-STE100 US English (FR-007). Do not
commit, push, or merge without the maintainer's word.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: the reader that every check uses.

- [ ] T001 Create `ui/tests/repo/architecture-docs.test.ts` with helpers only: list the `.md`
      files under `docs/architecture/`; split frontmatter (first line `---`, next `---`) and parse
      it with the `yaml` package; extract body links that are `[text](target)` and not images,
      outside code fences (the rule of `validate.py` `LINK_RE`, research R5); resolve a target with
      OKF §6 (URL, leading `/` from the bundle root, else from the file's directory) and classify it
      as concept, bundle file, repository file (outside the bundle), or URL. Name constants (no
      magic numbers, ESLint)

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

> Write these tests FIRST, ensure they FAIL before implementation.

- [ ] T002 [US1] Test `us1_01_root_index_lists_12_sections_in_arc42_order` in
      `ui/tests/repo/architecture-docs.test.ts`: `docs/architecture/index.md` frontmatter has
      `data-model.md` Bundle.okf_version `"0.3"`, Bundle.title, Bundle.description (one sentence),
      Bundle.license `LicenseRef-Proprietary`; the body links the arc42 template credit (FR-008);
      it lists `sections/01-…` to `sections/12-…` in order with the file names of
      [contracts/bundle-layout.md](contracts/bundle-layout.md#tree) (FR-001, FR-010)
- [ ] T003 [US1] Test `us1_02_each_claim_names_an_existing_source` in the same file: each
      concept has `data-model.md` Concept.type, Concept.title, Concept.description,
      Concept.sources (one or more, each with `id`, `resource`, `title`), Concept.generated (`by`,
      `at`) (FR-012); each source `resource` and body link that resolves outside the bundle names
      an existing repository file (FR-019); each footnote label equals a `sources[].id` (FR-003)
- [ ] T004 [US1] Test `us1_04_a_section_without_a_source_says_what_is_missing` in the same file:
      each section concept cites at least one source of its row in `data-model.md` "Section
      sources", or contains "No source in the repository describes" (FR-005); no `mermaid` or
      `plantuml` fence and no image in any concept (FR-001a)
- [ ] T005 [US1] Run `cd ui && npx vitest run --config vitest.repo.config.ts tests/repo/architecture-docs.test.ts`;
      confirm T002–T004 fail because `docs/architecture/` is missing; record the output in this task

### Implementation for User Story 1

- [ ] T006 [US1] Add to `justfile`: the variable `docs_bundle := "docs/architecture"` and the
      recipe `docs-check` with its Vitest step only (step 3 of
      [contracts/docs-check.md](contracts/docs-check.md#recipes)); call `just docs-check` from
      `lint`
- [ ] T007 [US1] Write `docs/architecture/index.md` (root frontmatter per T002, credit to
      `arc42/arc42-template` `b062033`, CC BY-SA 4.0, structure only, research R10; list of the 12
      sections with one-sentence summaries) and `docs/architecture/log.md` (OKF §9, first entry)
- [ ] T008 [US1] Write `docs/architecture/sections/index.md` (OKF §8, no frontmatter; one entry
      per section with its description)
- [ ] T009 [P] [US1] Write `docs/architecture/sections/01-introduction-and-goals.md` from its
      row in `data-model.md` "Section sources" (purpose and scope, quality goals, stakeholders)
- [ ] T010 [P] [US1] Write `docs/architecture/sections/02-architecture-constraints.md` from its
      row (constraints as a table: constraint, source)
- [ ] T011 [P] [US1] Write `docs/architecture/sections/03-context-and-scope.md` from its row
      (business and technical context tables: neighbor, direction, data; FR-001a)
- [ ] T012 [P] [US1] Write `docs/architecture/sections/04-solution-strategy.md` from its row
- [ ] T013 [P] [US1] Write `docs/architecture/sections/05-building-block-view.md` from its row
      (level-1 overview table; links to block concepts come in T043)
- [ ] T014 [P] [US1] Write `docs/architecture/sections/06-runtime-view.md` from its row
- [ ] T015 [P] [US1] Write `docs/architecture/sections/07-deployment-view.md` from its row
- [ ] T016 [P] [US1] Write `docs/architecture/sections/08-cross-cutting-concepts.md` from its row
- [ ] T017 [P] [US1] Write `docs/architecture/sections/09-architecture-decisions.md` from its row
- [ ] T018 [P] [US1] Write `docs/architecture/sections/10-quality-requirements.md` from its row
      (link each budget to its definition in the constitution, never copy it; FR-004)
- [ ] T019 [P] [US1] Write `docs/architecture/sections/11-risks-and-technical-debts.md` from its
      row
- [ ] T020 [P] [US1] Write `docs/architecture/sections/12-glossary.md` from its row
- [ ] T021 [US1] Run `just docs-check`; all US1 tests pass. Do quickstart Q2; record the result

**Checkpoint**: US1 works on its own: a reader goes root → section → source; gate 1 checks it.

---

## Phase 4: User Story 2 - Agents read and update the documentation as an OKF bundle (Priority: P2)

**Goal**: the OKF skills in the repository, the conformance check, and every element,
principle, and feature concept.

**Independent Test**: `just docs-check` passes with the validator step; quickstart Q1 and Q6.

### Tests for User Story 2 ⚠️

- [ ] T022 [P] [US2] Test `us2_skills_are_the_pinned_upstream_copies` in
      `ui/tests/repo/architecture-docs.test.ts`: `.claude/skills/okf-generate/` and
      `.claude/skills/okf-consume/` hold exactly the files of OKF commit `527e81a` `skills/okf-*`
      (list in the test, research R4), and `.claude/skills/OKF-LICENSE.md` exists (FR-015)
- [ ] T023 [P] [US2] Test `us2_elements_follow_the_type_table` in the same file: each
      `data-model.md` Concept.type is one of the "Concept types" table and its file sits in that
      type's directory with the file-name rule; level-2 blocks only under `building-blocks/domain/`,
      `api/`, `repository/` (FR-002, FR-002a); each element links to its section and each section
      links to each element of its type (FR-002, FR-016)
- [ ] T024 [P] [US2] Test `us2_every_decision_principle_and_feature_has_a_concept` in the same
      file: one `Architecture Decision` per `## R<N>` heading of each `specs/00N-*/research.md` and
      per row of the constitution stack table (FR-006); one `Constitution Principle` per
      `### <roman>.` heading of `.specify/memory/constitution.md` and one `Feature` per `specs/NNN-*`
      folder, each linking to its source file (FR-016a)
- [ ] T025 [P] [US2] Test `us2_indexes_trust_and_lifecycle` in the same file: each directory has
      an `index.md` without frontmatter (root excepted) that lists each concept and subdirectory
      (FR-011); each `data-model.md` Concept.verified actor starts with `human:` (FR-013); each
      Concept.superseded_by, and each `sources[].resource` that is a concept, is also a body link
      (FR-014, research R7)
- [ ] T026 [US2] Run the Vitest file; confirm T022–T025 fail; record the output in this task

### Implementation for User Story 2

- [ ] T027 [US2] Copy `skills/okf-generate/` and `skills/okf-consume/` from a clone of
      `open-knowledge-format/open-knowledge-format` at commit
      `527e81aff55992be21507e97004286789126f88c` (check `git rev-parse HEAD`) unchanged to
      `.claude/skills/okf-generate/` and `.claude/skills/okf-consume/`; copy `LICENSE.md` to
      `.claude/skills/OKF-LICENSE.md` (research R4). T022 passes
- [ ] T028 [US2] Add to `justfile` the pins `okf_commit`, `okf_python_image`, `okf_pyyaml`
      ([contracts/docs-check.md](contracts/docs-check.md#justfile-pins-one-place-principle-ix)) and
      step 1 of `docs-check`: `.claude/skills/okf-generate/scripts/validate.py --strict` on
      `docs_bundle` in `okf_python_image`, PyYAML installed with `--require-hashes` into a folder
      inside the container (research R5)
- [ ] T029 [US2] Run `just docs-check` on the US1 bundle; fix each validator finding in
      `docs/architecture/`
- [ ] T030 [P] [US2] Write `docs/architecture/principles/` (index and one concept per
      principle I–XI; one paragraph each, link to the constitution heading; FR-016a)
- [ ] T031 [P] [US2] Write `docs/architecture/features/` (index and one concept per
      `specs/001-*` to `specs/006-*`; one paragraph each, link to its `spec.md`; FR-016a)
- [ ] T032 [P] [US2] Write `docs/architecture/building-blocks/` level 1 (index; `api`, `domain`,
      `features`, `repository`, `testkit`, `verus-trusted`, `ui`, `database`, `image`; dependencies
      from the Cargo manifests; FR-002a)
- [ ] T033 [P] [US2] Write `docs/architecture/building-blocks/domain/` level 2 (index; one
      concept per module of `crates/domain/src/`)
- [ ] T034 [P] [US2] Write `docs/architecture/building-blocks/api/` level 2 (index; one concept
      per module of `crates/api/src/`, `routes/` as one module)
- [ ] T035 [P] [US2] Write `docs/architecture/building-blocks/repository/` level 2 (index; one
      concept per module of `crates/repository/src/`)
- [ ] T036 [P] [US2] Write `docs/architecture/runtime/` (index; one scenario per user-story path
      of `specs/001-tasklists-tracer/spec.md` and `specs/003-ui-property-tests/spec.md`, plus the
      idempotency sweep of `crates/repository/src/sweeper.rs`; each links the blocks it passes)
- [ ] T037 [P] [US2] Write `docs/architecture/deployment/` (index; nodes from `compose.yaml`,
      `Dockerfile`, `.github/workflows/ci.yml`)
- [ ] T038 [P] [US2] Write `docs/architecture/cross-cutting/` (index; one concept per rule that
      section 08's source row names)
- [ ] T039 [P] [US2] Write `docs/architecture/decisions/` (index; `<feature>-r<N>.md` for each
      research entry of 001–006, `stack-<concern>.md` for each constitution stack row; each links
      its record, its principles, and its feature; FR-006)
- [ ] T040 [P] [US2] Write `docs/architecture/quality/` (index; one scenario per budget row and
      per quality standard; link the definition, never copy the value; FR-004)
- [ ] T041 [P] [US2] Write `docs/architecture/risks/` (index; trusted-list rules, open 001
      task T142, the viewer's CDN scripts without `integrity` per research R7)
- [ ] T042 [P] [US2] Write `docs/architecture/glossary/` (index; one term per definition at the
      top of each `specs/00N-*/spec.md` and constitution term; each links its definition)
- [ ] T043 [US2] Update the 12 section concepts in `docs/architecture/sections/` to link each
      element of their type, and the root `docs/architecture/index.md` to list each directory; add a
      `docs/architecture/log.md` entry
- [ ] T044 [US2] Run `just docs-check`; validator and all US1–US2 tests pass. Do quickstart Q1
      and Q6 (SC-004); record the results

**Checkpoint**: US1 and US2 work: an agent answers from the bundle with sources and trust tier.

---

## Phase 5: User Story 3 - Explore the architecture as a knowledge graph (Priority: P3)

**Goal**: the graph view, generated on demand and in CI.

**Independent Test**: `just docs-graph` writes `viz.html` with one node per concept; quickstart
Q4.

### Tests for User Story 3 ⚠️

- [ ] T045 [US3] Test `us3_graph_shows_every_concept_and_link` in
      `ui/tests/repo/architecture-docs.test.ts`: read the JSON embedded in
      `docs/architecture/viz.html`; its node ids equal the concept ids, and its edges equal the
      distinct concept-to-concept body links (SC-005, FR-017). Run it; confirm it fails (no file)

### Implementation for User Story 3

- [ ] T046 [US3] Add the recipe `docs-graph` to `justfile`: clone the OKF repository into
      `.cache/okf/<okf_commit>/` if missing and check `HEAD`; in `okf_python_image`, install the
      hash-pinned PyYAML and call `reference_agent.viewer.generate_visualization` on `docs_bundle`
      with the output `docs/architecture/viz.html`; print the counts (research R7). Make
      `docs-check` call it as step 2
- [ ] T047 [P] [US3] Add `docs/architecture/viz.html` to `.gitignore` (Principle X, FR-020)
- [ ] T048 [US3] In `.github/workflows/ci.yml` job `lint`, after the `just lint` step, upload
      `docs/architecture/viz.html` as the artifact `architecture-graph` with the
      `actions/upload-artifact` pin the workflow already uses; `just actionlint`, `just zizmor`, and
      `ui/tests/repo/workflow-invariants.test.ts` pass
- [ ] T049 [US3] Run `just docs-check`; T045 passes. Do quickstart Q4 in a browser; record the
      result

**Checkpoint**: US1–US3 work; the graph shows every concept and link.

---

## Phase 6: User Story 4 - The documentation does not drift from the code (Priority: P4)

**Goal**: planted faults prove the check; the pre-commit hook and the `AGENTS.md` rule.

**Independent Test**: `just docs-planted` rejects 3 of 3 patches; quickstart Q5 and Q8.

### Tests for User Story 4 ⚠️

- [ ] T050 [P] [US4] Test `ui/tests/repo/docs-planted-check.test.ts` for
      `scripts/docs-planted-check.sh`: exit 1 when the check fails with a finding, 0 when it
      passes, 2 when it cannot run ([contracts/docs-check.md](contracts/docs-check.md#scriptsdocs-planted-checksh));
      stub `just` through `PATH`, as `ui-planted-check.test.ts` stubs its commands. Run it; confirm
      it fails (no script)
- [ ] T051 [P] [US4] Test `us4_agents_md_holds_the_drift_rule` in
      `ui/tests/repo/architecture-docs.test.ts`: `AGENTS.md` contains "If a change alters an element
      that a concept describes: update that concept in the same change" and names
      `.claude/skills/okf-generate` (FR-021). Run it; confirm it fails

### Implementation for User Story 4

- [ ] T052 [US4] Write `scripts/docs-planted-check.sh` per the contract (copy `ui/node_modules`
      into a linked worktree once, as `scripts/ui-planted-check.sh` does; map validator exit 2 and
      setup errors to 2). T050 passes; `just shellcheck` passes
- [ ] T053 [P] [US4] Write `tests/docs-planted/d1-broken-link.patch`,
      `d2-missing-source.patch`, `d3-no-type.patch` as `git diff` output against the bundle, each
      with the header line of the contract
- [ ] T054 [US4] Add the recipe `docs-planted` to `justfile`
      (`scripts/check-planted-bugs.sh` with `PLANTED_DIR=tests/docs-planted`,
      `PROOF_CMD=scripts/docs-planted-check.sh`) and call it from `lint` after `docs-check`. Run it:
      3 of 3 rejected (quickstart Q5, SC-006)
- [ ] T055 [P] [US4] Add to `lefthook.yml` a pre-commit command `docs-check` with glob
      `docs/architecture/**` that runs `just docs-check` (research R9)
- [ ] T056 [US4] Update `AGENTS.md`: the FR-021 rule (Workflow section); the paths of the two
      OKF skills; a row "OKF validator + architecture-docs test" in the static analyzer table; a CI
      line for the `architecture-graph` artifact and for `just docs-check` and `just docs-planted`
      in gate 1. T051 passes

**Checkpoint**: all four stories work; faults and drift fail at merge time.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T057 Measure `just docs-check` warm (3 runs); record the times in `research.md` R9 against
      the plan target (under 30 s)
- [ ] T058 Run `just lint`; it passes
- [ ] T059 Maintainer review: quickstart Q3 (SC-002: 30 claims; SC-007: no copied values) and Q7
      (SC-003: a new contributor); record the results in this task
- [ ] T060 After the maintainer pushes the branch (their explicit word only): read gate 1 of the
      pull-request run; confirm `just docs-check` and `just docs-planted` ran and the
      `architecture-graph` artifact exists; record the run id in this task

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none
- **Foundational (Phase 2)**: empty
- **US1 (Phase 3)**: after T001
- **US2 (Phase 4)**: after US1 (the sections it links to, T043; the validator runs on them, T029)
- **US3 (Phase 5)**: after US1; best after US2 (a graph of 12 nodes shows little)
- **US4 (Phase 6)**: after US1 (patches change US1 files); T056 any time after T051
- **Polish (Phase 7)**: after all stories

### Within Each User Story

- Tests first; they fail; then implementation; the story's last task runs the checks
- In US2: T027–T029 before the concept tasks; T043 after T030–T042

### Parallel Opportunities

- US1: T009–T020 (one file each)
- US2: T022–T025 (one test each, same file: write them in one sitting or in sequence); T030–T042
  (one directory each)
- US3: T047 with T046
- US4: T050, T051, T053, T055

---

## Parallel Example: User Story 2

```bash
# After T027–T029, one agent per directory, each through okf-generate:
Task: "T030 principles/"   Task: "T031 features/"     Task: "T032 building-blocks/ level 1"
Task: "T033 domain/"       Task: "T034 api/"          Task: "T035 repository/"
Task: "T036 runtime/"      Task: "T037 deployment/"   Task: "T038 cross-cutting/"
Task: "T039 decisions/"    Task: "T040 quality/"      Task: "T041 risks/"   Task: "T042 glossary/"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. T001, then T002–T005 (tests fail)
2. T006–T021: root index, 12 sections, the check in `just lint`
3. **STOP and VALIDATE**: quickstart Q2; review a sample of section claims

### Incremental Delivery

1. US1 → arc42 sections readable and checked (MVP)
2. US2 → OKF conformance, skills, about 200 concepts
3. US3 → graph view and CI artifact
4. US4 → planted faults, pre-commit hook, `AGENTS.md` rule

---

## Notes

- [P] tasks = different files, no dependencies
- Concept tasks follow the rules above the phases; the validator and the Vitest file decide
- Commit after each phase only on the maintainer's word
