# AGENTS.md

Shared instructions for AI coding agents working in this repository.

## Workflow

This project uses [Spec Kit](https://github.com/github/spec-kit) (spec-driven development).

- Project principles live in `.specify/memory/constitution.md`; follow them.
- Feature specs, plans, and tasks live under `specs/<NNN-feature-name>/`.
- Typical flow: constitution → specify → (clarify) → plan → tasks → (analyze) → implement.

**Architecture documentation** (`docs/architecture/`: arc42 sections as an OKF v0.3 bundle, spec 006):

- If a change alters an element that a concept describes: update that concept in the same change, through the `okf-generate` skill (`.claude/skills/okf-generate/`)
- Read concepts with the `okf-consume` skill (`.claude/skills/okf-consume/`)
- An agent keeps the text and frontmatter keys that it did not write (OKF §4.1)
- Do not edit the two skills: they are copies of OKF at the `okf_commit` pin in the `justfile`
- Do not commit `docs/architecture/viz.html`: `just docs-graph` generates it

## Voice

Applies to chat replies, specs, plans, docs, commit messages, and PR descriptions.

- Start each chat reply with "**TL;DR**:" and one line stating the result or answer; details follow
- Be direct and imperative: "Run the script", "Load the file", "Do not edit core templates"
- Keep sentences short; one idea per line
- Write conditions as "If X: do Y"
- Give concrete examples inline with "e.g." and arrows (→)
- Use bold only for key points or lead-ins
- Do not hedge or add filler: no "perhaps", "might want to", "basically", "just"
- Do not narrate in first person: write "Branch created", not "I created the branch"
- Use ASD-STE100 (Simplified Technical English)
- Use MUST / SHOULD / MAY only in technical specifications (constitution, specs) as defined in RFC 2119 (updated by RFC 8174); not in chat
- Do not copy template scaffolding (FR-/SC- IDs, *(mandatory)*, [NEEDS CLARIFICATION]) into chat replies or commit messages; keep it inside spec artifacts
- Write in US English and use American spelling (e.g., "analyze", not "analyse")

Example:
- Avoid: "I think it might be a good idea to maybe split this requirement."
- Prefer: "If a requirement has two triggers: split it."

## CI

Workflow: `.github/workflows/ci.yml`. Each gate is a parallel job that calls the same `just` recipe as a local run.

- Gate 5 (`test-repo`) runs `just test-repo`: the repository tests and the testkit cleanup tests (`--features containers`)
- Gate 6 (`image`) builds the API image once and pushes it to `ghcr.io/<owner>/<repo>:sha-<git sha>`
- Gates 7–9 pull `...@sha256:<digest>` and never rebuild: they set `API_IMAGE` (read by `compose.yaml` and the justfile)
- Gate 4 (`tlc`) runs `just tlc`: every `formal/<Model>.tla` with its `.cfg` must pass (and match an `\* expect: no error, N distinct states` line if present); every `formal/<Model>_<variant>.cfg` must violate the property its `\* expect:` line names
- Gate 10 (`verify`) runs `just verify`: Verus proofs of `crates/domain` and `crates/api` (the crates of `verus_packages`) and the planted bugs in `proofs/planted/` (see `proofs/README.md`)
- Workflow `mutants.yml` (not a gate): cargo-mutants over `api` and `repository` in 8 shards (`just mutants-api-repo k/8`, then `just mutants-api-repo-check 8`); it runs when a pull request gets the label `mutants`
- Gates 2–3 (`just test`) end with `just test-ui-planted`: it applies each `ui/tests/planted/*.patch` and expects its UI property test to fail (`scripts/check-planted-bugs.sh` with `scripts/ui-planted-check.sh`)
- If a property test fails: replay it locally with the reported `seed` and `path` plus `endOnFailure: true` in that `fc.assert` call; never commit a replay
- If a code change stops a planted patch from applying: regenerate the patch (`git diff` of the bug, header line kept)
- If a pull request cannot push packages (fork, Dependabot): the image travels as the `api-image` artifact
- Path filter: `.github/ci-paths.yml` is the only list; a change under `.github/` or to `justfile` runs every gate
- Filters `proofs` (Rust, Cargo, toolchain, `proofs/**`) gate 10 and `formal` (`formal/**`) gate 4; a docs-only or spec-text change runs neither
- Decisions live in `scripts/ci-decide.sh` (the `changes` job runs it and prints the reason for each gate); `ui/tests/repo/ci-paths.test.ts` tests it
- `just repo-checks` (Vitest in `ui/tests/repo/`) runs inside gate 1 (`just lint`)
- Gate 1 also runs `just docs-check` (OKF validator, graph view, `ui/tests/docs/`) and `just docs-planted` (each `tests/docs-planted/*.patch` must fail `scripts/docs-planted-check.sh`), then uploads `docs/architecture/viz.html` as the artifact `architecture-graph`
- Update `picomatch` in `ui/package.json` together with the `dorny/paths-filter` pin in `ci.yml`, so `ci-paths.test.ts` matches CI
- Gate 9 (`perf`) measures `main` and the pull request on the same runner: `scripts/perf-baseline.sh` pulls the image of the last successful `main` run (`:sha-<main sha>`, `PERF_BASELINE_IMAGE`), `just perf` measures it, then the pull request image, then `scripts/compare-budgets.sh` compares the two
- If `main`'s image cannot be pulled (e.g. a fork without package read): gate 9 falls back to the `perf-budgets` artifact of that `main` run and says so in the log and job summary; a push to `main` measures alone and stores the artifact
- Required check: `CI result (required check)` (job `ci-ok`); skipped gates pass only through the path filter
- Tool versions: `taiki-e/install-action` entries in `ci.yml`; update them there
- If a gate needs a new variable: add it to the justfile with a local default, not to the workflow only

## Editor Setup

Implements "Tooling parity" in the constitution: editor, pre-commit, and CI report the same findings.

- Use the repo config only; do not add personal lint, format, or type-check overrides
- If a config file is missing: add it to the repo, not to editor settings
- Before pushing, run `just lint`; it is the same command CI gate 1 runs
- After cloning, run `npm ci` in `ui/`, then `ui/node_modules/.bin/lefthook install` to enable the
  pre-commit and commit-msg hooks (lefthook is pinned in `ui/package.json`)

**Language servers** (any editor):

| Language | Server | Required setting |
|----------|--------|------------------|
| Rust | `rust-analyzer` | Check command → `clippy` (e.g. VS Code: `"rust-analyzer.check.command": "clippy"`) |
| Svelte | `svelte-language-server` | Uses the repo `tsconfig.json` |
| TypeScript | `typescript-language-server` or `vtsls` | Use the workspace TypeScript version, not the editor's bundled one |
| ESLint | `vscode-eslint-language-server` | Uses the repo `eslint.config.js` (flat config) |
| TOML | `taplo` | Validates `Cargo.toml`, `rust-toolchain.toml`, `clippy.toml` |

**Static analyzers** (all run in `just lint`; versions pinned in the justfile and `ui/package.json`):

| Tool | Scope | Config |
|------|-------|--------|
| ShellCheck | `scripts/*.sh`, bash recipes in the justfile | `.shellcheckrc` |
| actionlint, zizmor | `.github/workflows/` | none (zizmor runs offline, auditor persona) |
| Workflow invariants | `.github/workflows/`: project rules actionlint misses (e.g. every `scripts/*.sh` a step runs is its own word and exists) | `ui/tests/repo/workflow-invariants.test.ts` |
| Verus (not in `just lint`) | `crates/domain`: proofs of the domain rules; `crates/api`: proofs of the static-path rules (gate 10, `just verify`) | pins in `justfile` (`verus_*`), `proofs/` |
| Trivy | npm lockfile in `ui/`: HIGH/CRITICAL vulnerabilities, license allow list | `trivy.yaml` |
| typescript-eslint (type-checked) | `ui/` | `ui/eslint.config.js` |
| Line length (Rust) | tracked `*.rs` lines longer than `max_width` | `rustfmt.toml` |
| Squawk | `crates/repository/migrations/` | `.squawk.toml` |
| cargo-machete | Rust dependencies | none |
| Knip | unused files, exports, and dependencies in `ui/` | `ui/knip.jsonc` |
| Semgrep CE | Rust, TypeScript, JavaScript, Dockerfile, workflows; fails on ERROR | `.semgrep/` (vendored rule packs), `.semgrepignore` |
| OKF validator + architecture-docs test | `docs/architecture/`: OKF v0.3 conformance (`validate.py --strict`), sources, links, arc42 order, graph view (`just docs-check`) | `.claude/skills/okf-generate/scripts/validate.py`, `ui/tests/docs/architecture-docs.test.ts` |
| `check-openapi-copies.sh` | `openapi/openapi.yaml` vs `specs/001-tasklists-tracer/contracts/openapi.yaml` (must be identical) | none |

To change the API contract: edit `openapi/openapi.yaml`, copy it to the spec folder; `just lint` checks they match.

To upgrade Verus: change `verus_version`, `verus_zip_sha256`, and `verus_rust_toolchain` in the `justfile` together, and the `vstd` version in `crates/domain/Cargo.toml` and `crates/api/Cargo.toml` to match. Dependabot does not track them. Run `just verify` after.

Run one with `just <name>` (e.g. `just shellcheck`, `just trivy-ui`). If a license list changes: edit `deny.toml` and `trivy.yaml` together.

**Formatters** (format on save):

- Rust → `rustfmt` via `rust-analyzer`, reading `rustfmt.toml`
- TypeScript, Svelte, JSON, YAML, Markdown → Prettier, reading the repo Prettier config
- SQL → `sqlfluff fix`, reading `.sqlfluff`

**VS Code extensions** (IDs for `.vscode/extensions.json`):

| Purpose | Extension ID |
|---------|--------------|
| Rust | `rust-lang.rust-analyzer` |
| Svelte | `svelte.svelte-vscode` |
| ESLint | `dbaeumer.vscode-eslint` |
| Prettier | `esbenp.prettier-vscode` |
| EditorConfig | `editorconfig.editorconfig` |
| TOML | `tamasfe.even-better-toml` |
| SQL lint | `dorzey.vscode-sqlfluff` |
| OpenAPI lint | `stoplight.spectral` |
| Dockerfile lint | `exiasr.hadolint` |
| TLA+ | `alygin.vscode-tlaplus` |
| Tests (E2E) | `ms-playwright.playwright` |
| Tests (UI) | `vitest.explorer` |
| Shell lint | `timonwong.shellcheck` |
| Static analysis | `semgrep.semgrep` |
| Unused code (UI) | `webpro.vscode-knip` |
| Migration lint | `sbdchd.squawk` |

If using another editor (e.g. Neovim, Zed, JetBrains): configure the same language servers and
formatters with the same repo config.

## Git

- Default branch: `main`.
- Each feature is developed on its own numbered branch (e.g. `001-feature-name`), created by Spec Kit's git extension.
- Branching and auto-commit settings: `.specify/extensions/git/git-config.yml`.
