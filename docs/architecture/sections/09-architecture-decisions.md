---
type: arc42 Section
title: 09 Architecture Decisions
description: Where the project records its architecture decisions, with the topic of each record.
tags: ["09"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-08T09:59:51Z" }
sources:
  - id: constitution-stack
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Technology Stack and Engineering Standards
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Research of feature 001
  - id: research-002
    resource: ../../../specs/002-proved-domain/research.md
    title: Research of feature 002
  - id: research-003
    resource: ../../../specs/003-ui-property-tests/research.md
    title: Research of feature 003
  - id: research-004
    resource: ../../../specs/004-rust-test-hardening/research.md
    title: Research of feature 004
  - id: research-005
    resource: ../../../specs/005-verus-pilot/research.md
    title: Research of feature 005
  - id: research-006
    resource: ../../../specs/006-arc42-okf-docs/research.md
    title: Research of feature 006
---

The repository records decisions in two places. The constitution fixes the stack. Each feature holds a `research.md` file with one `R<N>` entry for each decision.

| Record                                      | Decides                                                                                                                                                  | Source                |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------- |
| Constitution, stack table                   | Language, framework, database, UI, hosting, formal methods, proofs, tests, containers, and tooling                                                       | [^constitution-stack] |
| `specs/001-tasklists-tracer/research.md`    | List address format, task order, duplicate submissions, concurrency, rate limit, API shape, UI architecture, formal model, configuration, and containers | [^research-001]       |
| `specs/002-proved-domain/research.md`       | How Verus proofs sit in product code, which functions are proved, planted bugs, tool pins, gate 10, and the trusted list                                 | [^research-002]       |
| `specs/003-ui-property-tests/research.md`   | Property tests of the UI with `fast-check`: seeds, generators, model-based tests, and planted bugs                                                       | [^research-003]       |
| `specs/004-rust-test-hardening/research.md` | Cleanup of test containers, sweep schedule under controlled time, the model for cleanup, and mutation runs on CI                                         | [^research-004]       |
| `specs/005-verus-pilot/research.md`         | Proofs for the static-path rules in `api`, proof statements, planted bugs, and the trusted list                                                          | [^research-005]       |
| `specs/006-arc42-okf-docs/research.md`      | This documentation: OKF bundle, checks, graph view, planted faults, and authoring rules                                                                  | [^research-006]       |

See also the [solution strategy](04-solution-strategy.md) and the [architecture constraints](02-architecture-constraints.md).

# Decision concepts

Each decision has its own concept, grouped by its record.

Feature 001 research:

- [001 R10: Your lists in the browser](../decisions/001-r10.md) - The UI stores recently used lists in browser local storage only and never sends them to the API.
- [001 R11: Formal model](../decisions/001-r11.md) - One TLA+ module models the add-task lock and the stale status change, and TLC checks its invariants.
- [001 R12: Runtime configuration](../decisions/001-r12.md) - One `Config` struct in the API loads, validates, and defaults all runtime settings from environment variables.
- [001 R13: Containers and build](../decisions/001-r13.md) - A multi-stage Dockerfile builds a minimal runtime image, and Compose runs hardened services with a separate metrics listener.
- [001 R14: Testing map](../decisions/001-r14.md) - Each test level has one tool and one scope, from domain properties to load tests.
- [001 R1: List address format](../decisions/001-r1.md) - Lists use random version 4 UUIDs as addresses, and tasks keep time-ordered version 7 UUIDs.
- [001 R2: Task order and the task limit under concurrency](../decisions/001-r2.md) - Each add-task transaction locks the list row, so positions stay contiguous and the task limit cannot be raced.
- [001 R3: Duplicate submissions](../decisions/001-r3.md) - Every write request carries an idempotency key that the server stores in the same transaction as the change.
- [001 R4: Concurrent status changes](../decisions/001-r4.md) - Each task carries a version, and a status change succeeds only when the client sends the current version.
- [001 R5: Rate limit](../decisions/001-r5.md) - The API limits write requests with an in-process sliding-window log keyed by client address.
- [001 R6: Title rules](../decisions/001-r6.md) - Titles are trimmed and measured in grapheme clusters, with the limits held as domain constants.
- [001 R7: API shape and errors](../decisions/001-r7.md) - The API has one resource per user action and reports errors as RFC 9457 problem details with type URIs from one module.
- [001 R8: Storage failures](../decisions/001-r8.md) - Every storage failure maps to one problem type with a retry hint, and transactions roll back.
- [001 R9: UI architecture](../decisions/001-r9.md) - A static SvelteKit build with a client generated from the OpenAPI document is served by the API process on one origin, with security headers on every response.

Feature 002 research:

- [002 R10: Trusted list and its check](../decisions/002-r10.md) - One table lists every assumption the proofs trust, and a repository test checks that each named test exists.
- [002 R11: Constitution Check item in the plan template](../decisions/002-r11.md) - The plan template needs no override, because it derives its gates from the constitution.
- [002 R1: How proof code sits in product code](../decisions/002-r1.md) - Proof code uses attributes on product functions behind a feature flag, so normal builds ignore it.
- [002 R2: unsafe in Verus-generated code](../decisions/002-r2.md) - Every crate keeps `unsafe_code` forbidden, and only the verify recipe caps that lint.
- [002 R3: Where real status changes decide stale](../decisions/002-r3.md) - The repository locks the task row and calls the proved domain function, so the proved rule decides staleness.
- [002 R4: Which functions are proved](../decisions/002-r4.md) - Every domain function that implements a rule of the version, position, or task-limit requirements is proved.
- [002 R5: Spec constants in proof statements](../decisions/002-r5.md) - Proof statements use named spec constants defined once, separate from the product constants.
- [002 R6: Planted bugs](../decisions/002-r6.md) - One patch per planted bug proves that the proofs reject wrong code, and a runner applies the patches in temporary worktrees.
- [002 R7: Tool pins and installation](../decisions/002-r7.md) - The task runner pins the Verus tool, its hash, and its Rust toolchain, and one recipe installs them locally and in CI.
- [002 R8: Gate 10 in CI](../decisions/002-r8.md) - A new CI job runs the proofs and the planted bugs, and a path filter runs it only when proof inputs change.
- [002 R9: Model check only when the model changes](../decisions/002-r9.md) - The TLC gate runs only when the formal model or CI configuration changes.

Feature 003 research:

- [003 R10: Where the planted re-check runs and what it costs](../decisions/003-r10.md) - A `just` recipe runs the UI planted re-check, and `just test` calls it after the UI tests.
- [003 R11: Guards: no network, no shipped bytes](../decisions/003-r11.md) - Two guards keep UI property tests off the network and keep `fast-check` out of the shipped bundle.
- [003 R1: Dependency: `fast-check` only](../decisions/003-r1.md) - The UI property tests use `fast-check` alone, without the Vitest plugin package.
- [003 R2: Fixed seed and replay](../decisions/003-r2.md) - One fixed seed, set once in the test setup, drives every UI property test.
- [003 R3: Runs per property](../decisions/003-r3.md) - Each property keeps the library default run count and lowers it only after a measurement shows a time budget breach.
- [003 R4: Shared generators (Principle IX)](../decisions/003-r4.md) - One module holds every UI test generator, and it derives valid data from the generated API types and limits.
- [003 R5: Where failed-save properties run (US1)](../decisions/003-r5.md) - Failed-save properties drive the real client code with a stubbed `fetch` and check the resulting message against the set the catalog can produce.
- [003 R6: Product changes for responses outside the contract (FR-002 to FR-005)](../decisions/003-r6.md) - The UI client accepts a response field only if it matches the API contract, and otherwise falls back to a safe value.
- [003 R7: Out-of-order responses (US3)](../decisions/003-r7.md) - Out-of-order response tests use the `fast-check` scheduler to reorder stubbed replies against an in-memory fake server.
- [003 R8: Model-based tests (US2 #3, US4)](../decisions/003-r8.md) - Stateful UI components get model-based tests built on the `fast-check` command API, with `fireEvent` for input.
- [003 R9: Planted bugs for UI tests (FR-014)](../decisions/003-r9.md) - UI planted bugs reuse the existing planted-bug runner through its command hook and a new UI check script.

Feature 004 research:

- [004 R10: TLA+ model change (Principle V)](../decisions/004-r10.md) - One TLA+ model covers the test-container cleanup domain, trimmed to interleavings and matched step for step to the plan.
- [004 R11: `createdAt` and the 255-byte name (FR-008, FR-009)](../decisions/004-r11.md) - The tests parse `createdAt` as RFC 3339 and check that a file with the longest valid name is served.
- [004 R12: Host port in use at container start (rootless Docker)](../decisions/004-r12.md) - The container start retries with a new container when Docker picks a host port that is already in use.
- [004 R13: Two cleanups remove one container at the same time](../decisions/004-r13.md) - A removal that answers that it is already in progress waits for the removal to end and then counts as removed.
- [004 R14: Mutation run over api and repository on GitHub CI](../decisions/004-r14.md) - The mutation run over `api` and `repository` runs in shards on GitHub CI, triggered by a pull request label, and is not a gate.
- [004 R15: A child process holds a copy of another test's lock file](../decisions/004-r15.md) - The child-process lock test lives in its own test binary.
- [004 R16: Mutants that hang or allocate without end](../decisions/004-r16.md) - Mutation runs use a nextest profile with a slow-test timeout, and skip the functions that carry a Verus spec.
- [004 R17: Two sweep tests share one database](../decisions/004-r17.md) - The two sweep tests hold one static lock so they never sweep at the same time under the plain test runner.
- [004 R1: Why containers leak](../decisions/004-r1.md) - Test containers leak because the shared container sits in a `static` that never runs its drop code.
- [004 R2: Cleanup unit: the test process](../decisions/004-r2.md) - Each test process cleans up its own containers and the containers of processes that died without cleanup.
- [004 R3: In-progress mark: a held file lock](../decisions/004-r3.md) - A held file lock marks a test process as in progress, and the lock disappears when the process ends for any reason.
- [004 R4: Container labels and recorded names](../decisions/004-r4.md) - Each container gets a package label and an owner label, and the harness records its name before the engine creates it.
- [004 R5: When cleanup runs](../decisions/004-r5.md) - Cleanup runs at normal exit, on a termination signal, and in the next process after a kill, and a failed cleanup only warns.
- [004 R6: Where the cleanup code lives, and the engine seam](../decisions/004-r6.md) - The cleanup code lives in a feature-gated `containers` module of `testkit`, behind a small engine trait.
- [004 R7: Repository pool wait under load (FR-007)](../decisions/004-r7.md) - The shared test pool gets a longer wait bound, and isolated test pools and product defaults keep their short bound.
- [004 R8: Sweep schedule under controlled time (FR-010)](../decisions/004-r8.md) - The sweeper `run` function takes the interval and the sweep job as parameters so a test can control time.
- [004 R9: Bound for a sweep that never ends (FR-011)](../decisions/004-r9.md) - The sweep test wraps the real sweep in a real-time timeout that names the sweep when it expires.

Feature 005 research:

- [005 R10: Formal model](../decisions/005-r10.md) - Leave the formal model unchanged, because the feature changes no state, transition, or behavior.
- [005 R1: Where the functions live](../decisions/005-r1.md) - Keep the two path functions in the `api` crate and give `api` the same optional Verus setup as `domain`.
- [005 R2: Rewrite for Verus](../decisions/005-r2.md) - Rewrite both path functions over bytes with the same results, using only std functions that the proof library specifies.
- [005 R3: Loops, not recursion](../decisions/005-r3.md) - Write the proved functions as loops with attribute-style Verus invariants, not as recursion.
- [005 R4: Proof statements](../decisions/005-r4.md) - State the proofs in one Verus block that follows the spec words and names the requirement on each postcondition.
- [005 R5: Planted bugs and the runner](../decisions/005-r5.md) - Add planted bugs for the new proofs and make the runner handle free functions, several packages, and one crate per group.
- [005 R6: Trusted list](../decisions/005-r6.md) - Extend the trusted list for the new proofs and trace its entries to two specs.
- [005 R7: Gate 10 in CI](../decisions/005-r7.md) - Leave the CI workflow unchanged, because `just verify` stays the one command and the path filter already covers `api`.
- [005 R8: Example tests before the rewrite](../decisions/005-r8.md) - Write example tests against the unchanged code first, then rewrite until the proofs pass.
- [005 R9: Build output on disk](../decisions/005-r9.md) - Keep Verus build output and planted worktrees under `target/` and use no temporary directory in gate 10.

Feature 006 research:

- [006 R10: Authoring rules](../decisions/006-r10.md) - Agents write concepts through `okf-generate` with fixed project rules for authorship, sources, links, and text.
- [006 R11: Formal model](../decisions/006-r11.md) - Leave the formal model unchanged, because the feature adds documentation and checks only.
- [006 R12: Python in the project](../decisions/006-r12.md) - Allow three tool-mandated Python files that run only in the pinned container and write no project code in Python.
- [006 R1: OKF version and source](../decisions/006-r1.md) - Use OKF `v0.3` from the maintained OKF repository at one fixed commit for every tool and skill.
- [006 R2: Bundle location, metadata, and CI gate](../decisions/006-r2.md) - Place the bundle in `docs/architecture/` so a docs-only change runs only gate 1.
- [006 R3: Concepts, types, and size](../decisions/006-r3.md) - Write one concept per section, element, principle, and feature, in one directory per kind.
- [006 R4: OKF agent skills in the repository](../decisions/006-r4.md) - Copy the two OKF skills unchanged into `.claude/skills/` with their license text.
- [006 R5: Conformance check](../decisions/006-r5.md) - Run the OKF validator in strict mode in a pinned Python container.
- [006 R6: Project checks beyond the validator](../decisions/006-r6.md) - Add one Vitest file for the project rules that the OKF validator cannot check.
- [006 R7: Graph view](../decisions/006-r7.md) - Generate the graph page with the OKF viewer at the pinned commit and never commit it.
- [006 R8: Planted faults](../decisions/006-r8.md) - Plant three documentation faults and check that `just docs-check` fails on each.
- [006 R9: Gates, hooks, and agent instructions](../decisions/006-r9.md) - Run the docs check in gate 1 and in the pre-commit hook, and name the skills in `AGENTS.md`.

Constitution stack table:

- [Stack: Backend language](../decisions/stack-backend-language.md) - The constitution fixes Rust as the backend language.
- [Stack: Code proofs](../decisions/stack-code-proofs.md) - The constitution fixes Verus for code proofs.
- [Stack: Containers](../decisions/stack-containers.md) - The constitution fixes Docker or Podman with Compose for containers.
- [Stack: Database](../decisions/stack-database.md) - The constitution fixes PostgreSQL as the database.
- [Stack: Database access](../decisions/stack-database-access.md) - The constitution fixes SQLx with compile-time checked queries for database access.
- [Stack: Formal methods](../decisions/stack-formal-methods.md) - The constitution fixes TLA+ with TLC for formal models.
- [Stack: HTTP server](../decisions/stack-http-server.md) - The constitution fixes Axum on Tokio as the HTTP server.
- [Stack: Image build cache](../decisions/stack-image-build-cache.md) - The constitution fixes cargo-chef and BuildKit cache mounts for image builds.
- [Stack: Image checks](../decisions/stack-image-checks.md) - The constitution fixes Trivy and container-structure-test as image checks.
- [Stack: Load tests](../decisions/stack-load-tests.md) - The constitution fixes k6 for load tests.
- [Stack: Migrations](../decisions/stack-migrations.md) - The constitution fixes embedded, forward-only migrations that apply at startup.
- [Stack: Secret scanning](../decisions/stack-secret-scanning.md) - The constitution fixes gitleaks for secret scanning.
- [Stack: Task runner and hooks](../decisions/stack-task-runner-and-hooks.md) - The constitution fixes `just` and `lefthook` as task runner and hooks.
- [Stack: Tests](../decisions/stack-tests.md) - The constitution fixes the test tools for each layer.
- [Stack: UI](../decisions/stack-ui.md) - The constitution fixes Svelte with SvelteKit and strict TypeScript for the UI.
- [Stack: UI hosting](../decisions/stack-ui-hosting.md) - The constitution fixes one origin where the API process serves the UI bundle.
- [Stack: UI images](../decisions/stack-ui-images.md) - The constitution fixes build-time image optimization for the UI.
- [Stack: UI text](../decisions/stack-ui-text.md) - The constitution fixes Paraglide JS as the UI message catalog.

[^constitution-stack]: Constitution, Technology Stack and Engineering Standards

[^research-001]: Research of feature 001

[^research-002]: Research of feature 002

[^research-003]: Research of feature 003

[^research-004]: Research of feature 004

[^research-005]: Research of feature 005

[^research-006]: Research of feature 006
