# Quickstart: Validate the arc42 Architecture Documentation

Feature: [spec.md](spec.md) · Plan: [plan.md](plan.md) · Contracts:
[bundle-layout.md](contracts/bundle-layout.md), [docs-check.md](contracts/docs-check.md)

## Prerequisites

```sh
export PATH="$HOME/.cargo/bin:$PATH" DOCKER_HOST=unix:///run/user/1000/docker.sock
cd ui && npm ci && cd ..
```

Docker runs the pinned Python container; no Python on the host. The first `just docs-graph`
fetches the OKF repository into `.cache/okf/` (network needed once).

## Q1. The bundle conforms and passes the project checks (US2.1, FR-009, FR-012, FR-019)

```sh
just docs-check
```

Expected: `validate.py` prints "… 0 errors, 0 warnings, 0 info. The bundle is conformant.";
the graph line prints the concept and edge counts; `architecture-docs.test.ts` passes.

## Q2. The 12 sections in arc42 order (US1.1, FR-001, SC-001)

Open `docs/architecture/index.md` on GitHub or in an editor, then its `sections` entry.

Expected: the root lists only subdirectories; `sections/index.md` lists sections 01–12 with the arc42 names, in order, each with a one-sentence summary. Each
section has content or states what is missing (FR-005).

## Q3. Claims trace to sources (US1.2, FR-003, FR-004, SC-002, SC-007)

Pick 30 claims across all sections (at least 2 per section). For each: follow its footnote to the
`sources` entry, open the file or URL.

Expected: 30 of 30 sources exist and support the claim. Search the bundle for numbers and
version strings (`grep -rnE '[0-9]+(\.[0-9]+)+|[0-9]{2,}' docs/architecture --include=*.md`):
each hit is a section or requirement number, a date, or an ID, not a value copied from its
definition (SC-007).

## Q4. The graph view (US3, FR-017, FR-018, SC-005)

```sh
just docs-graph
```

Expected: the printed concept count equals
`grep -rlE '^type: ' docs/architecture --include=*.md | wc -l`. Open
`docs/architecture/viz.html` in a browser with network access (the page loads Cytoscape.js and
marked from a CDN, research R7). Select a Quality Scenario: the panel shows its frontmatter,
text, outgoing links, and backlinks. Search for "idempotency" and filter by type
`Architecture Decision`: only matching nodes show.

In CI: download the artifact `architecture-graph` of the gate 1 job.

## Q5. Planted faults fail the check (US4, FR-019, SC-006)

```sh
just docs-planted
```

Expected: 3 of 3 patches rejected (`d1-broken-link` → W115, `d2-missing-source` → the Vitest
repository-path test, `d3-no-type` → W120), each line naming the concept file.

## Q6. Agents read the bundle (US2, FR-015, SC-004)

Start a new agent session with only `docs/architecture/` and the `okf-consume` skill. Ask 5
questions, e.g.:

1. Which building block writes task lists to storage?
2. Which decision made the UI client generated from the OpenAPI document?
3. Which quality scenarios measure the API image?
4. Which principle forbids committing generated code?
5. Which feature added the Verus proofs of `crates/api`?

Expected: 5 of 5 answers match the repository; each names its concepts, sources, trust tier
("unverified" until the maintainer confirms), and staleness (none set).

## Q7. A new contributor finds answers (US1, SC-003)

Give a person new to the repository the 5 questions of Q6 and only `docs/architecture/index.md`
as the start.

Expected: each answer in under 5 minutes, at most 3 index levels from the root.

## Q8. The drift rule (FR-021)

```sh
grep -n "update that concept in the same change" AGENTS.md
```

Expected: one line, naming `okf-generate`.
