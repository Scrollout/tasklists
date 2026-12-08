---
type: Quality Scenario
title: Mutation score
description: The mutation score of domain stays at or above the threshold of Principle III.
tags: ["10", testing]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-iii
    resource: ../../../.specify/memory/constitution.md#iii-test-first-non-negotiable
    title: Constitution, Principle III
  - id: justfile
    resource: ../../../justfile
    title: justfile
  - id: check-mutation-score
    resource: ../../../scripts/check-mutation-score.sh
    title: scripts/check-mutation-score.sh
  - id: research-004
    resource: ../../../specs/004-rust-test-hardening/research.md
    title: Spec 004, research R14
  - id: ci-doc
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI
---

# Mutation score

Stimulus: CI runs the test recipe. Measure: the share of mutants of `domain` that the tests kill,
against the threshold in [Principle III](../../../.specify/memory/constitution.md#iii-test-first-non-negotiable).[^constitution-iii]
This scenario is part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

`just test` runs `cargo mutants` on `domain` and calls
[`scripts/check-mutation-score.sh`](../../../scripts/check-mutation-score.sh) with the
`mutation_min` variable of the [justfile](../../../justfile).[^justfile][^check-mutation-score]
The workflow `mutants.yml` runs the same tool over `api` and `repository` when a pull request
has the label `mutants`; it is not a gate.[^ci-doc][^research-004]

# Measured on

- Building block: [domain](../building-blocks/domain.md).
- Principle: [Principle III, test first](../principles/iii-test-first.md).
- Decisions: [004 R14, mutation run over api and repository](../decisions/004-r14.md),
  [stack: tests](../decisions/stack-tests.md).

[^constitution-iii]: Constitution, Principle III

[^justfile]: justfile

[^check-mutation-score]: scripts/check-mutation-score.sh

[^research-004]: Spec 004, research R14

[^ci-doc]: AGENTS.md, CI
