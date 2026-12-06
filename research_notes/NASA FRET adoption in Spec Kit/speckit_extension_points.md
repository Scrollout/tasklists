# Spec Kit extension points for plugging in NASA FRET (or a FRET-wrapping script)

Method: local read-only inspection of /home/marius/my-project/.specify and .claude/skills (installed Spec Kit 1.4.7), plus upstream github/spec-kit docs and catalogs fetched 2026-12-04 (main at commit abed385...). Upstream docs paths below are relative to https://github.com/github/spec-kit/blob/main/ ; raw files fetched from raw.githubusercontent.com/github/spec-kit/main/.

## 1. Upstream version, dates, and project state

### Takeaway
Spec Kit is fast-moving (repo created 2025-08-21; latest release v1.4.7 on 2026-12-02; roughly weekly patch releases). The local install is exactly the latest, 1.4.7. Extension/preset/workflow/integration APIs are all stable enough to be documented as "schema_version 1.0", but the hook mechanism is agent-interpreted prose, not a runtime.

### Cited Findings
- Repo created 2025-08-21; first release v0.0.1 published 2025-08-22 (release list pages 1-3 via GitHub API) — [GitHub API](https://api.github.com/repos/github/spec-kit/releases)
- v0.0.52 published 2025-09-23; v0.8.17 published 2026-05-28 — [GitHub releases API](https://api.github.com/repos/github/spec-kit/releases?per_page=100&page=2)
- Latest releases: v1.4.0 (2026-11-10), v1.4.1 (11-16), v1.4.2 (11-17), v1.4.3 (11-19), v1.4.4 (11-23), v1.4.5 (11-25), v1.4.6 (12-01), v1.4.7 (2026-12-02) — [Releases](https://github.com/github/spec-kit/releases)
- Install: `uv tool install specify-cli --from git+https://github.com/github/spec-kit.git@v1.4.7`; also PyPI route documented — [v1.4.7 release](https://github.com/github/spec-kit/releases/tag/v1.4.7), [docs/install/pypi.md](https://github.com/github/spec-kit/blob/main/docs/install/pypi.md)
- Local: `.specify/init-options.json` has `speckit_version: 1.4.7`, `integration: claude`, `ai_skills: true`, `script: sh`, `feature_numbering: sequential`; `.specify/integration.json` has `installed_integrations: [claude]`, `invoke_separator: "-"` — local files
- Docs are organized as extensions/, presets/, workflows/, workflow-steps/, integrations/ (+ catalogs and publishing pages for each) — [docs/ tree](https://github.com/github/spec-kit/tree/main/docs)
- Requires Python CLI `specify`; extension/preset code lives in `specify_cli` Python package — [docs/extensions/api.md](https://github.com/github/spec-kit/blob/main/docs/extensions/api.md)

### Inferences
- Because releases are ~weekly and APIs gained features quickly (events, skill resources, replace-section, workflow overlays all appear within 1.3-1.4), pin `requires.speckit_version` conservatively (e.g. `>=1.4.0,<2`) for anything depending on newer fields.

### Gaps
- Not checked: whether any 2.x pre-release exists; release list shows 1.4.7 as newest.

## 2. Extension system: manifest, commands, config, dependencies

### Takeaway
An extension is a directory with `extension.yml` (schema_version "1.0") plus Markdown command files (and optional scripts/templates/config). It is installed with `specify extension add`, registered per active integration as skills/commands. A FRET integration is naturally an extension: one or more `speckit.fret.<cmd>` commands whose Markdown instructs the agent to run a wrapper script.

### Cited Findings
- Manifest top-level keys: `schema_version`, `extension{id,name,version,description,author,repository,license,homepage}`, `requires{speckit_version (required), tools[], commands[], scripts[]}`, `provides{commands[], templates[], scripts[], config[]}`, `hooks`, `events`, `tags`, `defaults`, `config.defaults`. At least one of provides.commands/templates/scripts, hooks, events is required — [docs/extensions/api.md](https://github.com/github/spec-kit/blob/main/docs/extensions/api.md), [developing.md](https://github.com/github/spec-kit/blob/main/docs/extensions/developing.md)
- Extension ID pattern `^[a-z0-9-]+$`; command name pattern `^speckit\.[a-z0-9-]+\.[a-z0-9-]+$` (e.g. `speckit.fret.formalize`); version PEP 440 (SemVer recommended) — [developing.md#validation-rules](https://github.com/github/spec-kit/blob/main/docs/extensions/developing.md)
- Command object fields: `name`, `file` (relative to ext root, no absolute / `..`), `description`, `aliases`, `resources` — developing.md
- Command file = Markdown with YAML frontmatter (`description`, optional `tools`, optional `scripts: {sh:, ps:}`); body is an agent prompt template. Placeholders: `$ARGUMENTS`, `{SCRIPT}`, `__SPECKIT_COMMAND_<NAME>__` (cross-command reference rendered per integration) — developing.md "Command File Format"
- Script path rewriting: frontmatter `scripts.sh: ../../scripts/bash/helper.sh` (>=2 `../`) targets project core scripts `.specify/scripts/bash/helper.sh`; bare `scripts/helper.sh` targets `.specify/extensions/<id>/scripts/helper.sh`. `{SCRIPT}` in the body is replaced with the selected variant; generated output may drop the frontmatter `scripts` key — developing.md
- `provides.scripts[].runtimes` is a subset of `bash`, `powershell`, `python` and is "informational only, not used to select or invoke the script" — api.md / developing.md
- Skill resources: `provides.commands[].resources` lists extension-relative files/globs copied into the generated skill dir (e.g. `.claude/skills/speckit-<ext>-<cmd>/scripts/...`); non-empty list switches to copy mode where NO paths are rewritten; symlinks rejected; `.sh` with shebang made executable — developing.md "Skill resources"; introduced in 1.4.3 ("feat(extensions): copy declared resources into extension skills (#5383)") — [v1.4.3](https://github.com/github/spec-kit/releases/tag/v1.4.3)
- Config: declared via `provides.config[{name, template, description, required}]`; layered precedence: extension defaults -> `.specify/extensions/<id>/<id>-config.yml` -> `local-config.yml` (gitignored; local `.specify/.gitignore` already lists `extensions/*/local-config.yml`) -> env vars `SPECKIT_<EXT>_*`. Spec Kit does NOT validate `config_schema`; the extension must validate. Non-Python commands must implement merging themselves — developing.md "Configuration Files"; local `/home/marius/my-project/.specify/.gitignore`
- Tool requirements: `requires.tools: [{name, version, required}]`. Documented in manifest schema; the FRET-relevant question is enforcement — the git extension declares `tools: [{name: git, required: false}]` locally, and catalog entries (aee, vurnix, dotdog) declare `required: true` tools such as `python >=3.11`, `aee`, `vurnix` — local `.specify/extensions/git/extension.yml`; [catalog.community.json](https://raw.githubusercontent.com/github/spec-kit/main/extensions/catalog.community.json). I did NOT find documentation stating that Spec Kit probes PATH for these tools at install; treat as advisory metadata (see Gaps).
- Extension-to-extension dependency: community catalog entry `assure` carries `requires.extensions: [{id: illustrate, version: ">=2.0.0,<3.0.0", required: true}]` — catalog.community.json. This field is NOT described in the developing.md/api.md manifest schema I read (source: catalog only).
- Install routes: `specify extension add --dev <dir>` (copy, not a live link), `add <name> --from <zip-url>`, or from a catalog. `.extensionignore` (gitignore dialect via pathspec) excludes dev files — developing.md
- Registry: `.specify/extensions/.registry` JSON records version, `manifest_hash`, `enabled`, `priority`, `registered_commands{claude:[...]}`, `registered_skills[]` — local `/home/marius/my-project/.specify/extensions/.registry`
- Extension-provided templates and scripts always resolve as `replace`; `strategy` key rejected (composable strategies are preset-only) — developing.md
- Runtime: no sandbox/language restriction documented for extension scripts. Examples bundle bash, PowerShell AND Python (git ext has `scripts/{bash,powershell,python}`); community extensions require node (docguard), python+uv (arch-governance), jq, etc. — local `.specify/extensions/git/scripts/`; catalog.community.json
- Security stance: "Community entries are unvetted third-party code. Maintainers check catalog metadata, not extension code" — [docs/extensions/catalogs.md](https://github.com/github/spec-kit/blob/main/docs/extensions/catalogs.md)

### Inferences
- A FRET wrapper may be written in any language the host has; the extension only needs a command .md that tells the agent to execute it. Windows support would need `.ps1` parity (the git ext ships bash + PowerShell + Python for that reason; PowerShell 5.1 deprecation was announced in 1.4.7 per release notes).
- FRET itself (Electron app / `fret-electron`, `fretCLI`, Python/Node tooling for realizability checking via Kind2/CoCoSim) is external to Spec Kit; the extension can only declare it as a `requires.tools` entry and fail gracefully in the command body if absent (git ext's "Graceful Degradation" section is the model).
- The `resources` copy mode is the way to ship a wrapper script into `.claude/skills/<skill>/` so the skill is self-contained for Claude.

### Gaps
- Whether `specify extension add` actually fails when a `required: true` tool is missing: not found in docs read; would need reading `src/specify_cli/extensions.py`.
- `requires.extensions` semantics not documented in the pages read.

## 3. Hooks: events, dispatch, optional vs mandatory, conditions

### Takeaway
Hooks are NOT executed by a Spec Kit runtime. Each core command's prompt (SKILL.md) instructs the agent to read `.specify/extensions.yml`, filter, and print a hook block; for mandatory hooks it must then invoke the slash command itself. So every hook is an agent-executed slash command, never a raw script. Conditions are not evaluated in the agent path.

### Cited Findings
- Event names, all `before_<cmd>` and `after_<cmd>`: specify, plan, tasks, implement, analyze, checklist, clarify, constitution, converge (+ bundled-bug events `before/after_bug_assess|bug_fix|bug_test`). Local extensions.yml additionally has `taskstoissues`. Each event accepts a single hook object or a list — [developing.md "hooks"](https://github.com/github/spec-kit/blob/main/docs/extensions/developing.md); local `/home/marius/my-project/.specify/extensions.yml`
- Local skills with hook handling (all contain `extensions.yml`): constitution, checklist, analyze, implement, converge, plan, clarify, specify, tasks — grep of `/home/marius/my-project/.claude/skills/*/SKILL.md`
- Project hook registry `.specify/extensions.yml`: `installed: [git]`, `settings.auto_execute_hooks: true` (documented as "reserved and not consulted"), `hooks.<event>: [ {extension, command, enabled, optional, priority, prompt, description, condition} ]` — [api.md "Hook Configuration"](https://github.com/github/spec-kit/blob/main/docs/extensions/api.md); local file
- Manifest hook fields: `command`, `priority` (int >=1, default 10; "current command templates surface hooks in configured YAML order instead"), `optional` (default true in manifest schema), `prompt`, `description`, `condition` — api.md
- Registration copies manifest `hooks` into `.specify/extensions.yml` (local file shows the git ext's 17 hook entries with `extension: git` added and `enabled: true`) — local files
- Dispatch procedure (verbatim logic in local `/home/marius/my-project/.claude/skills/speckit-specify/SKILL.md`, lines ~25-57 and ~239-275): (1) if `.specify/extensions.yml` exists read `hooks.<event>`; (2) on YAML parse error, tell the user and continue; (3) drop `enabled: false`; (4) skip hooks with a non-empty `condition` ("leave condition evaluation to the HookExecutor implementation"); (5) convert command name dots to hyphens (`speckit.git.commit` -> `/speckit-git-commit`); (6) optional hook: print "Optional Hook ... Prompt ... To execute: /cmd" and let the user decide; mandatory (`optional: false`): print "Automatic Hook ... EXECUTE_COMMAND: <cmd>" and the agent MUST invoke it and wait before continuing
- `after_*` hooks sit in a section titled "Mandatory Post-Execution Hooks" that "MUST be completed before reporting completion" — local speckit-specify SKILL.md
- `condition` grammar (HookExecutor only): `config.<path>` or `env.<VAR>` with `is set`, `==`, `!=`; command templates do not evaluate it and skip such hooks — api.md. Consequence: a hook with a condition will NEVER fire in the agent path.
- Local hooks in use: `before_constitution` -> git.initialize (mandatory), `before_specify` -> git.feature (mandatory), everything else -> `speckit.git.commit` optional — local extensions.yml
- Hooks can reference any registered command, not only the extension's own (`command`: "typically from provides.commands, but can reference any registered command") — developing.md
- Multiple hooks per event run in YAML order in agent path; `priority` only affects Python `HookExecutor` — api.md
- Hook execution is deterministic only as far as the LLM follows the SKILL.md prose; the instruction text itself says "Emitting the block alone does not run the hook" — local speckit-specify SKILL.md

### Inferences
- A mandatory `after_specify` hook for FRET (`optional: false`) forces the agent to run `/speckit-fret-formalize` right after `/speckit-specify` writes spec.md, but enforcement is by prompt, not by code. For hard gating use a workflow shell step or CI (sections 6/7).
- Never set `condition` on a FRET hook if it must fire; it will be silently skipped.
- The hook invokes slash commands only: there is no "run this script" hook type. Script-only reaction to agent lifecycle exists separately as `events` (next item).
- Hook failure semantics (does a failing mandatory hook abort the parent command?) are not specified; the parent command just waits for the agent to run it.

### Gaps
- No documented behavior for a hook command that fails; no documented timeout.
- `before_converge/after_converge` are documented; the local converge skill has hook text but the local extensions.yml only registers git hooks for the 9 other events (git ext does not hook converge).

## 4. Runtime events (script-only, agent lifecycle)

### Takeaway
A second mechanism, `events`, runs a script directly on coding-agent lifecycle events (not Spec Kit commands). Not suitable for "after specify" semantic triggers, but could back a `pre_tool_use`/`post_tool_use` guard on spec.md edits.

### Cited Findings
- Top-level `events:` in extension.yml maps canonical names `session_start`, `pre_tool_use`, `post_tool_use`, `user_prompt_submit`, `stop`, `session_end` to a command whose frontmatter has `scripts: {sh, ps}`; the script runs directly, the Markdown body is NOT sent to the agent; each integration supports only a subset — [api.md "Extension Runtime Events"](https://github.com/github/spec-kit/blob/main/docs/extensions/api.md), developing.md `events`
- Community extension `gates` uses Claude Code PreToolUse/PostToolUse/Stop hooks plus git and CI boundaries — [catalog.community.json](https://raw.githubusercontent.com/github/spec-kit/main/extensions/catalog.community.json) entry `gates`
- Which events the local `claude` integration supports: not verified (see docs/integrations/claude.md).

### Inferences
- `post_tool_use` on writes to `specs/**/spec.md` could trigger a deterministic FRET check without LLM mediation, but is Claude-specific in practice and would fire on every edit.

### Gaps
- Per-integration event support matrix not read.

## 5. Presets, template overrides, composition

### Takeaway
Templates resolve through a 4-layer stack; the local project already uses the top layer (a project-local override of spec-template.md carrying the EARS FR block). A FRET extension can contribute an appended spec section or its own new template (e.g., formal-requirements template) via either a preset (append/prepend/wrap/replace-section) or an extension template (replace only).

### Cited Findings
- Resolution precedence, highest first: (1) project-local `.specify/templates/overrides/`, (2) enabled presets by priority then ID, (3) enabled extension contributions by priority then ID, (4) core defaults. Lower number wins. An extension cannot outrank a preset by priority — [docs/presets/overview.md](https://github.com/github/spec-kit/blob/main/docs/presets/overview.md)
- Strategies: `replace`, `prepend`, `append`, `wrap` (placeholder `{CORE_TEMPLATE}` in templates/commands, `$CORE_SCRIPT` in scripts); templates and commands support all four; scripts only replace and wrap; composition needs a lower `replace` base. `replace-section` with `selector: requirements` replaces one heading's body (exactly one match required; fails on missing/duplicate heading; Markdown commands too, not scripts) — [docs/presets/developing.md](https://github.com/github/spec-kit/blob/main/docs/presets/developing.md); `replace-section` added in 1.4.3 ("bounded Markdown section replacement (#5462)")
- Preset manifest: `preset.yml` with `preset{id,name,version,description,author,...}`, `requires.speckit_version`, `provides.templates[{type: template|command|script, name, file, description, strategy, selector}]`, plus optional extension dependencies; `.presetignore` — presets/developing.md
- Commands are materialized into the agent's skill files at install/reconcile time, NOT resolved per invocation; templates and scripts ARE resolved when needed — presets/overview.md. So a preset that overrides `speckit.specify` rewrites `.claude/skills/speckit-specify/SKILL.md` at install.
- Local override: `.specify/templates/overrides/spec-template.md` differs from `.specify/templates/spec-template.md` only in the FR block (lines ~90-102): an HTML comment `<!-- EARS: While <precondition(s)>, When <trigger>, System MUST <response(s)>. Put every condition before System MUST. If a requirement has both a state and a trigger: use Complex. -->` then six typed examples:
  - `- **FR-001** (Ubiquitous): System MUST [response] ...`
  - `- **FR-002** (Event-driven): **When** [trigger], System MUST [response]`
  - `- **FR-003** (State-driven): **While** [state], System MUST ...`
  - `- **FR-004** (Unwanted behavior): **If** [fault], **then** System MUST ...`
  - `- **FR-005** (Optional feature): **Where** [feature], System MUST ...`
  - `- **FR-006** (Complex): **While** [state], **when** [trigger], System MUST ...`
  plus `FR-007/008` with `[NEEDS CLARIFICATION: ...]` — diff of local `/home/marius/my-project/.specify/templates/spec-template.md` vs `/home/marius/my-project/.specify/templates/overrides/spec-template.md`
- Resolver implementation: `.specify/scripts/bash/common.sh` `resolve_template_content`; override is checked first and returned verbatim; then presets sorted from `.specify/presets/.registry` (enabled, priority >=1 default 10); `resolve-template.sh <name> [--json]` prints content or `{"TEMPLATE_NAME","TEMPLATE_CONTENT"}`; `check-prerequisites.sh --template NAME` embeds it; `markdown_sections.py` implements section strategies — local `/home/marius/my-project/.specify/scripts/bash/`
- CLI: `specify preset add --dev <dir> --priority N`, `specify preset resolve spec-template`, `specify artifact info template:spec-template --json` — presets/developing.md
- Local `.specify/presets/` directory does not exist (no presets installed); only the override layer is in use — local file listing

### Inferences
- Because the local EARS block is in the override layer (highest precedence, always `replace`), a preset or extension template contributing to `spec-template` will be shadowed entirely for that template name. A FRET add-on to spec.md must either (a) go in a new template name (e.g. `formal-requirements-template`, which no override shadows), or (b) be edited into the project override itself.
- EARS is the structural bridge: FRET's native requirement language "FRETish" is EARS-derived (scope / condition / component / timing / response), so each typed FR line (When/While/If-then/Where) maps onto FRETish fields; the typed label `(Ubiquitous)`, `(Event-driven)` etc. is machine-parseable and the `FR-nnn` ID is a stable key. (FRETish structure is background knowledge from FRET documentation, not fetched here; verify in the FRET researcher's notes.)
- Constraint from the project memory: generated specs must not be edited without asking; fix through constitution + re-run. A FRET step that rewrites spec.md would violate that norm; it should write to a separate artifact and only report.

### Gaps
- Not read: presets/api.md details of dependency declaration warnings and `specify preset` for scripts resolved via CLI (#5415 mentions resolving script artifacts through CLI).

## 6. Workflows (multi-step automation with shell steps and gates)

### Takeaway
Workflows (`workflow.yml`) are the only documented mechanism that runs deterministic shell steps (with exit codes, JSON capture, timeout) between Spec Kit commands, and they provide named slots and overlays so a FRET check can be inserted without editing the bundled workflow. Hooks are agent prose; workflows are an engine.

### Cited Findings
- Local bundled workflow `.specify/workflows/speckit/workflow.yml` (id `speckit`, v1.0.1, requires `speckit_version >=0.8.5`): steps `specify` -> gate `review-spec` (approve/reject, on_reject abort) -> `plan` -> gate `review-plan` -> `tasks` -> `implement`; inputs `spec` (required string), `integration` (default "auto"). Registry at `.specify/workflows/workflow-registry.json` — local files. Upstream docs describe version 1.0.2 adding gate verdict inputs `speckit_review_spec_verdict` / `speckit_review_plan_verdict` (needs CLI 0.15.1+) — [docs/workflows/overview.md](https://github.com/github/spec-kit/blob/main/docs/workflows/overview.md). Local copy (1.0.1) predates those; the local doc/version mismatch is a minor drift.
- Step types: command (default; `command: speckit.x`, `input.args`, `integration`, `model`, `reasoning_effort`), prompt, `shell`, github, init, slot, gate, if, switch, while, do-while, fan-out, fan-in, workflow (composition) — [docs/workflow-steps/types.md](https://github.com/github/spec-kit/blob/main/docs/workflow-steps/types.md)
- Shell step: `type: shell`, `run:` executed through the platform shell (pipes/redirects ok), default `timeout` 300 s, non-zero exit/timeout fails the step and stops the run unless `continue_on_error: true`; `output_format: json` parses stdout into `output.data`; `env:` mapping binds values; `strict: true` rejects `{{` in `run`; env `SPECKIT_WORKFLOW_DIR` provided; `output_encoding` option added in 1.4.7 era — workflow-steps/types.md; [v1.4.7](https://github.com/github/spec-kit/releases/tag/v1.4.7)
- Security: shell steps run with user privileges; no capability sandbox; `requires` is advisory — types.md
- Captured output is stored unredacted in the run's `state.json` — types.md
- Slots: `- id: post-implement, type: slot, name: "..."` declares an overlay anchor skipped when unfilled; overlays can fill slots or insert/replace/remove steps without editing the package and cannot change the input schema — [workflow-steps/types.md "Workflow Slots"](https://github.com/github/spec-kit/blob/main/docs/workflow-steps/types.md), [docs/workflows/overview.md](https://github.com/github/spec-kit/blob/main/docs/workflows/overview.md), docs/workflows/overlays.md (listed, not read in full)
- Local bundled `speckit` workflow as installed shows no `slot` steps (the file I read has none), so overlay insertion would target step ids (e.g., after `specify`) rather than a named slot — local `.specify/workflows/speckit/workflow.yml`
- Run/resume: `specify workflow run speckit --input spec="..."`, `status <run_id>`, `resume <run_id>`; shell-only local workflows can run outside an initialized project — workflows/overview.md
- Community workflows catalog and community workflow *steps* catalog exist (docs/community/*) — release notes 1.4.6 ("generate community workflow directory/step directory")
- Custom step packages load Python code ("loading them executes Python code") — types.md

### Inferences
- Best deterministic placement for a gating FRET check: a `shell` step after `specify` (or between `review-spec` gate and `plan`) via workflow overlay, running `fret-wrapper --json specs/<feature>/spec.md`, with a gate on failure. Works with `output_format: json`.
- Workflows depend on the `specify workflow` CLI; ad-hoc `/speckit-*` slash use in Claude Code bypasses them.

### Gaps
- overlays.md and expressions.md not read in full; overlay YAML syntax not captured.

## 7. Integrations

### Takeaway
Integrations adapt Spec Kit to a coding agent (here `claude`, skills mode) and are not the right plug-in point for FRET; they determine how extension commands get exposed.

### Cited Findings
- Local: integration `claude` installed; manifests list skills under `.claude/skills/speckit-*/SKILL.md` with SHA-256 hashes; separate `speckit` manifest tracks scripts and templates — local `/home/marius/my-project/.specify/integrations/claude.manifest.json`, `speckit.manifest.json`
- Skill frontmatter exposed to Claude: `name`, `description`, `argument-hint`, `compatibility`, `metadata{author,source,version}`, `user-invocable: true`, `disable-model-invocation: false`; extension skills carry `metadata.source: extension:git` and are named `speckit-<ext>-<cmd>` — local `/home/marius/my-project/.claude/skills/speckit-git-commit/SKILL.md`, speckit-analyze/SKILL.md
- Local skills present: analyze, checklist, clarify, constitution, converge, git-{commit,feature,initialize,remote,validate}, implement, plan, specify, tasks — local listing
- Extension command `speckit.git.commit` becomes `/speckit-git-commit` (dot to hyphen, per `invoke_separator: "-"`) — local integration.json
- Integration authoring (external adapters): ZIP/tar with `integration.yml` + Python module exporting one `IntegrationBase` subclass; format bases Markdown/Toml/Yaml/Skills; adapters execute Python and require execution consent — [docs/integrations/api.md](https://github.com/github/spec-kit/blob/main/docs/integrations/api.md); `.specify/.gitignore` lists `integrations/packages/` — local
- Upstream lists ~45 agent integrations (claude, copilot, gemini, codex, cursor-agent, ...) — [docs/integrations/](https://github.com/github/spec-kit/tree/main/docs/integrations)

### Inferences
- A FRET extension written as Markdown commands is portable across all these agents automatically (rendered per integration), which is a reason to avoid agent-specific hooks.

### Gaps
- Per-integration `events` support not checked.

## 8. Local worked example: the `git` extension

### Takeaway
The bundled `git` extension (v1.0.10) is the complete template for a script-backed extension: manifest + 5 command .md files + config template + scripts in three languages + 17 hooks + graceful-degradation behavior.

### Cited Findings
- Layout: `.specify/extensions/git/{extension.yml, config-template.yml, git-config.yml, README.md, commands/*.md, scripts/{bash,powershell,python}/*}` — local listing
- Manifest: `requires.speckit_version ">=0.2.0"`, `requires.tools [{name: git, required: false}]`, `provides.commands` (5), `provides.config [{name: git-config.yml, template: config-template.yml, required: false}]`, `hooks` (17 events), `tags`, `config.defaults` — local `/home/marius/my-project/.specify/extensions/git/extension.yml`
- Command file pattern (`commands/speckit.git.commit.md`): frontmatter only `description`; body defines Behavior, Execution (exact bash/PowerShell command lines such as `.specify/extensions/git/scripts/bash/auto-commit.sh <event_name> [--message-file <path>]`), Configuration, Graceful Degradation. The agent runs the script; no `scripts:` frontmatter and no `{SCRIPT}` is used — local file
- Event-name awareness: the command asks the agent to infer the triggering event (e.g. `after_specify`) from hook context; the script takes it as argv[1] and reads `git-config.yml` `auto_commit.<event>.enabled` falling back to `auto_commit.default` — local files
- Safe argument passing: generated text is written to a temp file via the editing tool and passed as `--message-file`, never interpolated into a shell string (the script then deletes the file) — local `auto-commit.sh`, commit.md. Directly reusable pattern for passing FR text to a FRET wrapper.
- The scripts locate the project root themselves (`_find_project_root`) and exit 0 with warnings when prerequisites are missing — local `auto-commit.sh`
- Hook outputs: `before_specify` hook (`speckit.git.feature`) emits JSON containing `BRANCH_NAME` and `FEATURE_NUM`; the specify command notes them but does not use them to name the spec dir; "The spec directory and file are always created by this command, never by the hook" — local speckit-specify SKILL.md line ~77-114
- Core helper scripts available to extension commands: `check-prerequisites.sh --json [--require-spec] [--require-tasks] [--include-tasks] [--paths-only] [--template NAME]` returns `{"FEATURE_DIR": ..., "AVAILABLE_DOCS": [...]}`; `common.sh` provides `get_repo_root`, `resolve_template_content`, `has_jq`, `json_escape`; `create-new-feature.sh`, `setup-plan.sh`, `setup-tasks.sh`; `markdown_sections.py` — local `/home/marius/my-project/.specify/scripts/bash/`
- Current feature pointer: `.specify/feature.json` -> `{"feature_directory": "specs/001-add-task-title"}` (gitignored per-checkout state) — local files. (Note: `/home/marius/my-project/specs/` does not exist on the checked-out HEAD; feature dirs appear only on feature branches. `docs/pilot/` holds EARS pilot docs.)

### Inferences
- A FRET extension needs just: `extension.yml`, `commands/speckit.fret.formalize.md` (+ maybe `.check.md`), `scripts/{bash,python}/fret_wrap.*`, `config-template.yml` (paths to `fret` binary, output dir, strictness), hooks.

## 9. Community catalog: formal methods, EARS, requirement validation, testing

### Takeaway
No community extension for formal methods or FRET was found. EARS has a dedicated (unverified, 0-star) extension; requirement-to-test traceability and BDD extensions exist.

### Cited Findings
- Community catalog `extensions/catalog.community.json` (updated_at 2026-12-04T00:00:00Z) holds 209 extensions; I searched names/descriptions/tags for formal, FRET, temporal, model-check, EARS, requirement, verify, trace, test, validate — [catalog.community.json](https://raw.githubusercontent.com/github/spec-kit/main/extensions/catalog.community.json). Zero matches for "fret", "formal", "temporal" anywhere in any entry's JSON.
- `ears` v1.0.0 (author dhruv-15-03, created 2026-07-08, `verified: false`, 0 stars/downloads): commands `speckit.ears.author`, `speckit.ears.lint` (read-only lint report), `speckit.ears.convert` (free-form to EARS + traceability matrix); no hooks; `requires speckit_version >=0.9.0`; no tools — [catalog entry](https://raw.githubusercontent.com/github/spec-kit/main/extensions/catalog.community.json), [extension.yml](https://raw.githubusercontent.com/dhruv-15-03/spec-kit-ears/main/extension.yml). Its "five patterns" vs the local project's six (adds Complex).
- `trace` v1.0.0: requirement -> test traceability matrix from spec.md and test suite; 4 commands, 0 hooks — catalog
- `specassay-check` 0.5.6: "Gate 2 refuses silent gaps and emits a trace-manifest (trace-manifest.json)"; needs bash, python3; 1 hook — catalog
- `bdd` 1.0.3 (Gherkin from specs; 2 hooks), `spectest` 1.0.0 (test scaffolds from spec criteria), `v-model` 0.6.0 (paired dev/test spec generation, 14 commands), `verify` 1.0.3 and `staff-review` (post-implementation checks), `speckit-inventory` 0.1.1 (read-only inventory of live requirement and task IDs), `docguard` 0.51.0 (drift validation, traceability, SARIF/JUnit; node >=18), `arch-governance` 1.2.2 ("read-only, fail-closed validator"), `golden-demo` 0.3.0 (deterministic oracle, fuzz vectors seed=42), `aee` 1.5.2 (checks claims against evidence; requires external `aee` tool), `tdd` 1.1.2 (mutation-checked), `ci-guard` 1.0.0 (CI spec compliance gates) — catalog
- Catalog entry schema fields (useful if publishing): `name,id,description,author,version,download_url,repository,homepage,documentation,changelog,license,category,effect,requires,provides{commands,hooks counts},tags,verified,downloads,stars,created_at,updated_at` — catalog
- Local installed default catalog (`.specify/extensions/.cache/catalog.json`, updated 2026-09-28) lists only 5 bundled: agent-context, assess, bug, git, github — local file. Upstream `extensions/` dir also contains `selftest` and `template` — [extensions/ listing](https://github.com/github/spec-kit/tree/main/extensions)
- Community catalog is discovery-only (`install_allowed: false`); install via `specify extension add <name> --from <archive-url>` after vetting, or via own catalog with `install_allowed: true`. Catalog stack resolves: env `SPECKIT_CATALOG_URL` > `.specify/extension-catalogs.yml` > `~/.specify/extension-catalogs.yml` > built-ins — [docs/extensions/catalogs.md](https://github.com/github/spec-kit/blob/main/docs/extensions/catalogs.md)
- Publishing path: GitHub release + "Extension Submission" issue template, maintainers add to catalog — developing.md "Distribution"; docs/extensions/publishing.md (not read)

### Inferences
- FRET would be a first-of-kind entry; the closest structural analogs for design are `trace`/`specassay-check` (trace-manifest.json), `aee` and `vurnix` (external required CLI tool) and `ears` (requirement text conversion).

### Gaps
- I did not read source of ears/trace/specassay-check beyond catalog metadata; quality unknown (all `verified: false` is typical for community entries).
- No issues/discussions were searched for "formal verification"; GitHub issue search not run.

## 10. Where a "formalize requirements" step could sit (placement matrix)

### Takeaway
Five viable plug points, ranked by determinism: (1) workflow shell step, (2) CI script, (3) mandatory `after_specify`/`after_clarify` hook invoking a `speckit.fret.*` command that runs a wrapper, (4) standalone on-demand `/speckit-fret-formalize`, (5) analyze-time check (needs analyze override or a hook). Writing to a new `formal/` artifact beside spec.md avoids touching generated specs.

### Cited Findings (facts constraining each option)
- **Inputs available**: spec.md Functional Requirements lines are `- **FR-nnn** (Type): ...` (local override template above); analyze already builds a requirements inventory keyed on explicit `FR-###` ids — local `.claude/skills/speckit-analyze/SKILL.md` line ~123
- **Constitution**: local Principle II "Traceable Requirements" requires each FR to be tested by an acceptance scenario, each edge case to be covered by an FR, and each fault on the P1 path to have an FR — local `/home/marius/my-project/.specify/memory/constitution.md`
- **Hook points for the spec stage**: `before_specify`, `after_specify`, `before_clarify`, `after_clarify`, `before_plan` — api.md; none currently carry anything but git hooks — local extensions.yml
- **Analyze is read-only**: skill description "non-destructive cross-artifact consistency and quality analysis"; `after_analyze` and `before_analyze` hooks exist — local skills
- **Core analyze is not extensible by manifest**: no documented API to add a "check" to `/speckit-analyze`; the options are a hook on `before_analyze`/`after_analyze`, a preset overriding the `speckit.analyze` command (replace/append/wrap on commands is supported), or a separate extension command — presets/overview.md (strategies for commands), api.md hook events
- **Tasks/CI**: `scripts/bash/check-prerequisites.sh --json --require-spec` yields FEATURE_DIR so a CI/wrapper script can find spec.md; `.specify/feature.json` is gitignored so CI must derive the feature directory from the branch or `specs/*` glob — local files

### Inferences (placement options)
| Option | Trigger | Determinism | Reads | Writes | Notes |
|---|---|---|---|---|---|
| A. `after_specify` (and `after_clarify`) hook -> `/speckit-fret-formalize` | agent prose; `optional:false` => agent must run | medium (LLM-mediated, no failure semantics) | `FEATURE_DIR/spec.md` FR lines | `FEATURE_DIR/formal/requirements.fret.json` (or `.csv`), `formal/report.md` | Closest to "native" UX; do not use `condition`; keep command read-only wrt spec.md per project memory rule |
| B. Workflow `shell` step overlay after `specify` (before `review-spec` gate) | `specify workflow run speckit` | high (exit codes, JSON capture, gate) | spec.md | formal/ + JSON to state | Only for workflow users; stdout stored unredacted in state.json; default 300 s timeout |
| C. On-demand `/speckit-fret-formalize` (+ `/speckit-fret-check`) | user | n/a | spec.md, optionally plan.md | formal/ | Simplest MVP; zero reliance on hooks |
| D. Analyze-time: `before_analyze` hook or preset wrapping `speckit.analyze` to add a "Formal coverage" findings column | `/speckit-analyze` | medium | spec.md, formal/ | findings in analyze report (analyze itself writes nothing) | Wrap needs `{CORE_TEMPLATE}` placeholder; preset command overrides re-render skills at install |
| E. CI / git pre-commit script (outside Spec Kit) | push / PR | highest | spec.md, formal/ | exit code, SARIF/JUnit | Same wrapper script reused; community `gates`, `ci-guard`, `docguard` show the pattern |
| F. Runtime `events` (`post_tool_use`) | agent tool call | high but Claude-specific, noisy | edited file path | report | Not recommended as primary |

- Template side: add a `formal-requirements-template` (extension `provides.templates`, replace-only) for the output shape; do not try to append to spec-template while the project-level override shadows it (section 5).
- Dependency declaration: `requires.tools: [{name: fret-cli-or-wrapper, required: true|false}]` is advisory; plan a graceful-degradation branch in the command that checks `command -v` and prints install instructions (git ext pattern).
- Traceability linkage: FR-nnn ids are the join key between spec.md, formal/ and tasks.md/tests; the `specassay-check` trace-manifest.json and `speckit-inventory` are precedents for emitting id-keyed JSON.

### Gaps
- Whether FRET provides a headless CLI/API suitable for scripting (FRET exports requirements/variables as JSON/CSV and generates Lustre/CoCoSim/Kind2 artifacts; headless usage is limited) is outside this note's scope; the report writer should take it from the FRET-tooling research notes. This is the main feasibility risk for any script wrapper.
- No Spec Kit mechanism found for a command to return a machine-checked pass/fail that blocks the parent command (only workflow shell steps and CI can block).
- Did not verify behavior of mandatory hook when the hook command errors.

## 11. Constraints checklist (quick reference)

### Takeaway
Concise rules a FRET extension must satisfy.

### Cited Findings
- Extension id `^[a-z0-9-]+$`; commands `speckit.<id>.<cmd>`; manifest `schema_version: "1.0"`; `requires.speckit_version` mandatory — api.md
- Templates/scripts in extensions: replace-only; no `strategy` key — developing.md
- Hook command named in `hooks.<event>.command` must be registered (typically from `provides.commands`) — developing.md
- Agent-path hooks: `condition` => skipped; `priority` => ignored (YAML order); `auto_execute_hooks` => ignored — api.md
- After editing a dev extension: `specify extension remove` then `add --dev` again (copy, not link; preset docs state same; extension docs state `--dev` copies) — presets/developing.md, developing.md
- Bump extension version on every content change for `specify extension update` to deliver it — developing.md "Versioning"
- Path safety in resources: no absolute, `..`, negation, symlinks — developing.md
- PowerShell scripts must target Windows PowerShell 5.1 (presets doc) and 5.1 is being deprecated (1.4.7 notes) — presets/developing.md; [v1.4.7](https://github.com/github/spec-kit/releases/tag/v1.4.7)

### Inferences
- Windows/WSL: the local environment is WSL2 Linux with `script: sh`, so bash + Python are sufficient locally.

### Gaps
- Not verified: `specify extension add` behavior for missing required tools (see section 2).
