# Feature Specification: arc42 Architecture Documentation as an OKF Bundle with a Knowledge Graph

**Feature Branch**: `006-arc42-okf-docs`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "I want to create an arc42 technical documentation for this project.
The documentation must be packages/wired with Google okf. I want a knowledge graph too."
Source for "Google okf" given by the user: "Check examples to understand the implementation
https://github.com/GoogleCloudPlatform/open-knowledge-format".

In this spec, **System** means the Tasklists repository together with its build and CI checks.
**Bundle** means the architecture documentation as one Open Knowledge Format (OKF) bundle.
**Concept** means one OKF concept: one Markdown file with frontmatter that has a `type` (OKF §3.2).
**Element** means one arc42 item that a section describes, e.g. a building block, a runtime
scenario, a deployment node, a cross-cutting concept, an architecture decision, a quality
scenario, a risk, or a glossary term.

**Sources** (read 2026-12-08):

- OKF, the repository the user gave: `GoogleCloudPlatform/open-knowledge-format`, commit
  `8a8ff87` (2026-11-18). Its README says: "This repository is deprecated. OKF development has
  moved to open-knowledge-format/open-knowledge-format, which has the latest spec (v0.3)".
- OKF v0.3: `open-knowledge-format/open-knowledge-format`, commit `527e81a`, `SPEC.md`
  (bundle structure §3, frontmatter §4, provenance and trust §5, links §6, bundle graph §6.4,
  actors §7, index files §8, conformance §11). Agent skills `skills/okf-generate` and
  `skills/okf-consume` (Apache-2.0, `publisher: google`). Example bundles `bundles/*` with a
  `viz.html` graph view each.
- OKF reference tools: the bundle producer and the `visualize` graph viewer are Python; the
  viewer loads Cytoscape.js and marked from a CDN (README, "How it's built").
- arc42: `arc42/arc42-template`, commit `b062033` (2026-11-28), English template: 12 sections
  (1 Introduction and Goals, 2 Architecture Constraints, 3 Context and Scope, 4 Solution
  Strategy, 5 Building Block View, 6 Runtime View, 7 Deployment View, 8 Cross-cutting Concepts,
  9 Architecture Decisions, 10 Quality Requirements, 11 Risks and Technical Debts,
  12 Glossary). License: CC BY-SA 4.0 (`LICENSE.txt`).
- Repo: constitution v3.11.0 Principle IX (Single Source of Truth); `AGENTS.md` Voice
  (ASD-STE100, US English); project rule: no Python in the project except tool-mandated Python.

## Clarifications

### Session 2026-12-08

- Q: Which nodes does the knowledge graph show: only arc42 elements, or also the project's
  constitution principles and features? → A: B: arc42 elements, plus one concept per
  constitution principle and one per feature (001–006); each summarizes its source in one
  paragraph and links to it.
- Q: How should the arc42 views (context, building blocks, runtime, deployment) show their
  diagrams? → A: B: no diagrams; each view uses tables and lists, and the graph view shows the
  relations.
- Q: Before feature 006 counts as done, must the maintainer confirm every concept, so that each
  one records a human review? → A: A: concepts can merge as "unverified"; a confirmation is
  recorded only when the maintainer confirms a concept and states their actor id.
- Q: When a later change alters the architecture (e.g. a new crate or a new CI gate), what makes
  sure the matching concepts change in the same pull request? → A: B: a rule in `AGENTS.md`; agents
  update concepts through `okf-generate`.
- Q: How deep should the building block view go: crates and the UI app only (level 1), or also
  the modules inside each crate (level 2)? → A: C: level 1, plus level 2 for `domain`, `api`, and
  `repository` only.

## User Scenarios & Testing _(mandatory)_

The actors are the **maintainer** (reviews and merges changes), a **new contributor** (reads
the architecture for the first time), and an **AI agent** (reads or updates the documentation
for a task).

### User Story 1 - Read the architecture in arc42 order (Priority: P1)

A new contributor opens the documentation and reads the architecture of Tasklists section by
section, in the 12 arc42 sections. Each statement names the repository file, spec, or external
document that supports it, so the reader can check it.

**Why this priority**: The arc42 content is the core value. Without it, the OKF packaging and
the graph have nothing to show.

**Independent Test**: Open the documentation root. Go to each of the 12 sections. In each
section, pick statements and follow their sources → each source exists and supports the
statement.

**Acceptance Scenarios**:

1. **Given** the documentation root, **When** the reader opens it, **Then** it links the sections
   index, which lists the 12 arc42 sections in arc42 order, each with its number, name, and a
   one-sentence summary.
2. **Given** any statement in a section, **When** the reader follows its source, **Then** the
   source exists and supports the statement.
3. **Given** a value that the repository defines in one place (e.g. a limit, a budget, a version
   pin), **When** a section needs it, **Then** the section links to that place and does not
   copy the value.
4. **Given** an arc42 section with no supported content (e.g. no recorded risks), **When** the
   reader opens it, **Then** the section says so and names what is missing.
5. **Given** any arc42 view, **When** the reader opens it, **Then** it shows tables and lists,
   and no diagram or diagram code (FR-001a).
6. **Given** the documentation root, **When** the reader opens it, **Then** it credits the arc42
   template and its license as the source of the structure (FR-008).
7. **Given** any concept, **When** its text is checked, **Then** its prose, outside code, contains none of the
   filler words that `AGENTS.md` Voice forbids (e.g. "perhaps", "basically"), and a review finds
   it in ASD-STE100 US English (FR-007).

---

### User Story 2 - Agents read and update the documentation as an OKF bundle (Priority: P2)

An AI agent gets an architecture question (e.g. "Which building block writes task lists to
storage?"). It reads the bundle root, then only the index files and concepts it needs. It
answers with the concepts it used, their sources, their trust tier, and whether they are stale.
An agent that changes the documentation records how it made the change, and keeps what it does
not own.

**Why this priority**: The user requires OKF. OKF makes the documentation readable by agents
without special tools, and records provenance, trust, and freshness (OKF §1, §5).

**Independent Test**: Give an agent only the bundle and 5 architecture questions with known
answers from the repository → it answers each from the bundle and names source and trust tier.

**Acceptance Scenarios**:

1. **Given** the bundle, **When** an OKF v0.3 conformance check runs, **Then** it passes.
2. **Given** the bundle root, **When** an agent reads it, **Then** it finds the OKF version,
   title, scope description, and license of the bundle, and an index of the next level.
3. **Given** any concept, **When** an agent reads its frontmatter, **Then** it finds the type,
   title, description, sources, and who generated it and when.
4. **Given** a concept that an agent generated and no person confirmed, **When** a reader
   calculates its trust tier, **Then** the tier is "unverified".
5. **Given** the maintainer confirms a concept and states their actor id, **When** the
   confirmation is recorded, **Then** the trust tier becomes "human-reviewed".
6. **Given** the repository, **When** an agent looks for the OKF skills, **Then** it finds
   `okf-generate` and `okf-consume` at the pinned OKF version, with their license (FR-015).
7. **Given** a retired, replaced, or moved concept, **When** a reader opens it, **Then** it is
   marked deprecated and links to its replacement (FR-014).
8. **Given** the building block view, **When** an agent reads it, **Then** it finds one concept
   per crate, the UI, the database, and the image, and module concepts only for `domain`,
   `api`, and `repository`, each linked to its section (FR-002, FR-002a).
9. **Given** a research record entry or a constitution stack row, **When** an agent looks in
   the decisions, **Then** one decision concept links to it (FR-006).
10. **Given** a constitution principle or a feature, **When** an agent looks for it, **Then** one
    concept summarizes it in one paragraph and links to its source file (FR-016a).

---

### User Story 3 - Explore the architecture as a knowledge graph (Priority: P3)

The maintainer opens a graph view of the documentation. Each concept is a node; each link
between concepts is a directed edge. The maintainer selects a node (e.g. a quality scenario)
and sees its content, the concepts it links to, and the concepts that link to it (e.g. the
building blocks and decisions that support it).

**Why this priority**: The user asked for a knowledge graph. It shows relations that the
section order hides, e.g. which decisions affect which quality goals.

**Independent Test**: Open the graph view → the number of nodes equals the number of concepts
in the bundle, and the number of edges equals the number of links between two different
concepts (each path field to a concept is also a link, OKF §6.4).

**Acceptance Scenarios**:

1. **Given** the bundle, **When** the maintainer opens the graph view, **Then** each concept
   shows as one node, with its type.
2. **Given** a node, **When** the maintainer selects it, **Then** the view has its frontmatter,
   its text, its outgoing links, and the links that point to it (its backlinks).
3. **Given** the graph view, **When** the maintainer searches or filters, **Then** each node has
   the title, ID, tags, and type that the search and the type filter read.
4. **Given** the bundle, **When** the maintainer makes the graph view, **Then** the OKF
   reference `visualize` tool writes it as one HTML file in the bundle root (FR-018).

---

### User Story 4 - The documentation does not drift from the code (Priority: P4)

The maintainer changes the repository, e.g. renames a file that a concept cites as a source.
The check fails and names the concept and the missing source, so the documentation is fixed
in the same change.

**Why this priority**: Documentation that drifts gives wrong answers to people and agents. The
check makes drift visible at merge time.

**Independent Test**: Plant 3 faults, one at a time: a broken link between concepts, a source
path that does not exist, a concept without `type` → the check fails for each and names it.

**Acceptance Scenarios**:

1. **Given** a link between concepts whose target does not exist, **When** the check runs,
   **Then** it fails and names the concept and the link.
2. **Given** a source that names a repository path that does not exist, **When** the check
   runs, **Then** it fails and names the concept and the path.
3. **Given** a concept without a type, **When** the check runs, **Then** it fails and names the
   concept.
4. **Given** a graph view file added to the repository, **When** the check runs, **Then** it
   fails and names the file (FR-020).
5. **Given** `AGENTS.md`, **When** an agent starts a task, **Then** it finds the rule to update a
   concept in the same change, through `okf-generate` (FR-021).

---

### Edge Cases

- An arc42 section has no supported content (e.g. no recorded technical debt) → the section
  says so; nothing is invented.
- The architecture changes but every link and path still resolves → the drift check passes; the
  `AGENTS.md` rule (FR-021) and the pull-request review catch the stale text.
- A source file moves or is renamed → the check fails until the concept cites the new path.
- An architecture decision is replaced by a later one → the old decision concept stays, marked
  deprecated, and points to the new one (OKF §5.4).
- A concept moves to a new path → a short deprecated concept stays at the old path and points
  to the new path, so old links still work (OKF §5.4).
- Two concepts state different facts on the same topic → each concept links to the place that
  defines the fact (FR-003, FR-004), so the defining source wins; the check cannot see the
  conflict, and review (SC-002) must.
- A glossary term has a different meaning in a feature spec → the glossary links to the spec
  definition and names the feature.
- A concept is linked from no other concept → it is still listed in its directory index, so
  readers and agents can find it.
- A link points outside the bundle (e.g. to a spec file or the private GitHub repository) →
  it is an external link, not a graph edge; readers without repository access cannot follow it.
- A value changes often (e.g. a tool version) → the concept links to its definition and does
  not copy it.
- A person edits a concept that an agent generated → the agent keeps the person's text and
  unknown keys on its next update (FR-021; OKF §4.1; `okf-generate` rule 6).
- A reader opens the graph view without network access → the view cannot load its libraries
  (FR-018); the reader uses the index files instead (FR-011).
- A newer OKF version is released → the bundle keeps its declared version (FR-009, FR-010) and
  the pinned skills (FR-015) until a feature changes them.

## Requirements _(mandatory)_

### Functional Requirements

**arc42 content**

- **FR-001** (Ubiquitous): System SHALL hold architecture documentation of Tasklists with the
  12 arc42 sections, each with its arc42 number and name, in arc42 order.
- **FR-001a** (Ubiquitous): System SHALL describe each arc42 view with tables and lists only
  (CommonMark with GFM tables and footnotes, OKF §4.2), e.g. a context table with neighbor,
  direction, and data, and SHALL NOT embed diagrams or diagram code.
- **FR-002** (Ubiquitous): System SHALL give each element its own concept, with links to the
  section that holds it and to the related elements.
- **FR-002a** (Ubiquitous): System SHALL describe the building block view at arc42 level 1 for
  every crate, the UI, the database, and the container image, and at level 2 for the modules of
  `domain`, `api`, and `repository` only.
- **FR-003** (Ubiquitous): System SHALL state in the documentation only facts that a source
  supports: a repository file, a feature spec, the constitution, or a cited external document.
  Each concept SHALL list its sources, and each specific claim SHALL name its source.
- **FR-004** (Ubiquitous): System SHALL link to the place that defines a value (e.g. a limit,
  a performance budget, a configuration default, a version pin) and SHALL NOT copy the value
  into the documentation (constitution Principle IX).
- **FR-005** (Unwanted behavior): **If** a section or element has no supporting source,
  **then** System SHALL state that in the documentation and name what is missing, and SHALL
  NOT add content without a source.
- **FR-006** (Ubiquitous): System SHALL list each architecture decision of the constitution and
  of the feature research records as a decision concept that links to its record.
- **FR-007** (Ubiquitous): System SHALL write the documentation in ASD-STE100 US English.
- **FR-008** (Ubiquitous): System SHALL credit arc42 as the source of the structure, with its
  license, at the documentation root (an extension key of the root index frontmatter, OKF §4.1).

**OKF packaging**

- **FR-009** (Ubiquitous): System SHALL package the documentation as one bundle that conforms
  to OKF v0.3 (OKF §11.1).
- **FR-010** (Ubiquitous): System SHALL give the bundle root an index with the OKF version,
  title, scope description, and license (OKF §8.1), in the form of the OKF sample bundles: the
  description states the scope, then "Use it for …"; the body lists only the subdirectories.
- **FR-011** (Ubiquitous): System SHALL give each directory of the bundle an index that lists
  its concepts and subdirectories, each with its one-sentence description (OKF §8).
- **FR-012** (Ubiquitous): System SHALL give each concept a type, a title, a one-sentence
  description, a sources list, and a record of who generated it and when (OKF §4.1, §5.1, §5.2).
- **FR-013** (Unwanted behavior): **If** no person confirmed a concept and stated their actor
  id, **then** System SHALL NOT record a verification for that concept, and SHALL NOT derive
  an actor id from the machine or the git configuration.
  Concepts MAY merge with the trust tier "unverified"; the pull-request review is the merge gate.
- **FR-014** (Event-driven): **When** a concept is retired, replaced, or moved, System SHALL
  keep it as a deprecated concept that points to its replacement (OKF §5.4).
- **FR-015** (Ubiquitous): System SHALL hold the OKF agent skills `okf-generate` and
  `okf-consume` in the repository, with their Apache-2.0 license, so that agents write the
  documentation through `okf-generate` and read it through `okf-consume` (owner decision
  2026-12-08).

**Knowledge graph**

- **FR-016** (Ubiquitous): System SHALL link concepts to each other wherever the text names
  another concept, so that the bundle graph (OKF §6.4) holds the relations between elements.
- **FR-016a** (Ubiquitous): System SHALL hold one concept per constitution principle and one
  concept per feature (001–006). Each SHALL summarize its source in one paragraph, link to the
  source file, and SHALL NOT copy requirement text or values from it (Principle IX). arc42
  elements SHALL link to the principles and features that motivate them.
- **FR-017** (Ubiquitous): System SHALL provide a graph view of the bundle with one node per
  concept and one directed edge per link between two different concepts (each path field to a
  concept is also a link), with the type of each node, search, a type filter, and for a selected node its content, outgoing links, and backlinks.
- **FR-018** (Ubiquitous): System SHALL make the graph view with the OKF reference `visualize`
  tool, as one HTML file in the bundle root, made from the current bundle on each run (owner
  decision 2026-12-08).

**Drift check**

- **FR-019** (Unwanted behavior): **If** the bundle does not conform to OKF v0.3, a link
  between concepts does not resolve, or a source names a repository path that does not exist,
  **then** System SHALL fail the check of the change and name the concept and the fault.
- **FR-020** (Unwanted behavior): **If** a change adds a graph view file to the repository,
  **then** System SHALL fail the check of the change and name the file (Principle X: the view is
  generated, so no committed copy can differ from the bundle).
- **FR-021** (Ubiquitous): System SHALL state in `AGENTS.md` the rule "If a change alters an
  element that a concept describes: update that concept in the same change", that agents
  update concepts through `okf-generate`, and that an agent keeps the text and frontmatter keys
  it did not write (OKF §4.1).

### Key Entities

- **Bundle**: The whole architecture documentation; has an OKF version, title, scope
  description, license, and a tree of directories with index files.
- **Concept**: One arc42 section or element, constitution principle, or feature; has a type,
  title, description, sources, generation record, optional verifications, optional lifecycle
  status, and a text body.
- **Source**: A material a concept derives from; a repository path or an external URL, with a
  stable id that claims refer to.
- **Link**: A directed, untyped relation from one concept to another; the text near it names
  the kind of relation.
- **Graph view**: The nodes (concepts) and edges (links and path fields between concepts) of
  the bundle, for people to explore.
- **Check result**: Pass, or the list of faults, each with the concept and the fault.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 12 of 12 arc42 sections are present, in arc42 order; each section either has
  content or states what is missing.
- **SC-002**: In a review sample of 30 claims across all sections, 30 of 30 name a source, and
  the source supports the claim.
- **SC-003**: A new contributor answers 5 given architecture questions from the documentation,
  each in under 5 minutes, and reaches each answer in at most 3 index levels from the root.
- **SC-004**: An agent that has only the bundle answers 5 given architecture questions; 5 of 5
  answers match the repository and name their source and trust tier.
- **SC-005**: The graph view shows 100% of concepts as nodes and 100% of links between concepts
  as edges.
- **SC-006**: 3 of 3 planted faults (a broken link, a missing source path, a concept without a
  type) fail the check, and each failure names the concept.
- **SC-007**: 0 values that the repository defines elsewhere are copied into the documentation
  (review of all numbers and version strings in the bundle).

## Assumptions

- "Google okf" is the Open Knowledge Format. The user gave the Google repository; it is
  deprecated and points to `open-knowledge-format/open-knowledge-format`. This feature targets
  OKF v0.3 from that repository.
- "The project" is the Tasklists repository at `main` (`6432c35`): the Rust crates, the UI,
  the database, the container image, the CI gates, the formal models, the proofs, and the Spec
  Kit workflow.
- The documentation is Markdown, not AsciiDoc: an OKF concept is a Markdown file (OKF §3.2,
  §4). arc42 publishes its template in Markdown among other formats (`README.adoc`: "docx,
  markdown, docbook and others").
- The documentation uses the arc42 section names and order; it does not copy the arc42 help
  text, so CC BY-SA 4.0 share-alike does not apply to the content. The credit (FR-008) names
  the template anyway.
- The project has no Python except tool-mandated Python. The owner chose the OKF reference
  `visualize` tool for the graph view (FR-018), so it counts as tool-mandated Python. Only that
  tool is used; the OKF reference producer (BigQuery and Gemini) is not.
- The graph view loads Cytoscape.js and marked from a CDN when it opens (OKF README). A reader
  needs network access to open it; the bundle itself stays readable as plain files.
- `okf-consume` reads a bundle through its index files; its optional `scan.py` script is
  Python and is not required (`skills/okf-consume/SKILL.md`, step 2).
- Agents generate the first content. Each generated concept records the agent actor and time.
  No concept is "human-reviewed" until the maintainer confirms it and states their actor id.
- The arc42 views have no diagrams (FR-001a); the graph view shows the relations between
  concepts. arc42 allows tables: "Alternatively (or additionally) you can use a table" (context,
  `03_context_and_scope.adoc`); "use _one_ table for a short and pragmatic overview" (building
  blocks, `05_building_block_view.adoc`).
- The repository is private. External readers cannot follow links into it; this feature does
  not publish the documentation outside the repository.
- Out of scope: a rendered website or PDF, translations, documentation of other repositories,
  and changes to product code.
