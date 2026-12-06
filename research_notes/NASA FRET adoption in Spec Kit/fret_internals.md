# NASA FRET internals (research date 2026-12-04)

Method note: facts below come from GitHub API listings and raw repo files (HEAD cf0f913, 2026-04-10) fetched through a summarizing fetch tool. Verbatim quotes are limited to what the tool returned. Items I could not verify are in Gaps.

## Architecture, runtime, install, release cadence

### Takeaway
FRET is a Node/Electron/React desktop app with an ANTLR4 (JS) parser, actively maintained by NASA Ames. Latest release is v3.1.0 (2026-03-13). Source commits continue to 2026-04. Install is a source build (`npm run fret-install`) on Node 16-20 and Python 3.10-3.13.

### Cited Findings
- Repo: NASA-SW-VnV/fret; the app lives in `fret-electron/` (dirs: analysis, app, controller, docs, model, templates, test, tools; webpack configs for main, renderer and CLI) — [fret-electron tree](https://github.com/NASA-SW-VnV/fret/tree/master/fret-electron)
- Described as "a framework for the elicitation, specification, formalization, and analysis of system requirements"; validated on macOS, Linux, Windows; Apache 2.0; 2025 US Government copyright notice. README badge shows v3.1 but its license text still says "Version 3.0" (internal inconsistency) — [README](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/README.md)
- Stack from package.json (version field still "3.0"): electron ^27.0.1, electron-builder, react ^16.8, redux-toolkit, material-ui v4, slate (editor), antlr4 4.8.0 (JS runtime), webpack 5, jest 29, playwright; `ltlsim-core` local package. No `bin` entry. `pouchdb`/`leveldown` NOT listed in fret-electron/package.json (the fetch tool reported this; storage backend is in a sub-package/app/package.json or elsewhere, not verified). v2.9.0 notes mention bumping "level down", and v2.7.0 notes "choose input database before starting FRET" — [package.json](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/package.json), [v2.9.0 release](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.9.0), [v2.7.0 release](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.7.0)
- v2.7.0 (2023-08-30): "Redesigned code to support client server architecture. New architecture allows easier integration of third party code." — [v2.7.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.7.0)
- v2.8.0 (2023-12-15): upgraded to Node 18, Electron 27, Webpack 5 — [v2.8.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.8.0)
- Releases: v2.7.0 2023-08-30; v2.8.0 2023-12-15; v2.9.0 2024-05-23; v2.9.1 2024-11-15; v3.0.0 2025-03-27; v3.1.0 2026-03-13 (roughly 1-2 per year; author anmavrid) — [releases](https://github.com/NASA-SW-VnV/fret/releases)
- Latest commits (2026-04-06 to 2026-04-10, Andreas Katis, Anastasia Mavridou): replaced exec/execSync with spawn/spawnSync, SALT call fixes, NuSMV buffer fixes, README points to v3.1, publications list updated — [commits](https://github.com/NASA-SW-VnV/fret/commits/master). Newest commit seen 2026-04-10; I did not check for later ones beyond the first page of 5.
- v3.1.0 changes: R2U2 MLTL output (contributed by Collins Aerospace under a corporate CLA), PRISM syntax output, NuSMV 2.7.0 compat, Kind 2 tests loadable in simulator, hardened JKind dependency check — [v3.1.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.1.0)
- v3.0.0 (2025-03-27): probabilistic FRETish field with PCTL* output (PRISM syntax), requirement-based test generation (Kind 2 for past-time LTL, NuSMV for future and past), test obligations exportable as Lustre or SMV, test cases as JSON, revamped LTLSIM, Apache 2.0 adopted, Dockerfile .deb deps updated for Ubuntu 24.04 — [v3.0.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.0.0)
- Install (Linux/macOS): `git clone`; `cd fret/fret-electron`; `npm run fret-install`; `npm start`. Node v16.16.x-v20.19.x (nvm recommended), Python 3.10-3.13, gcc/g++/make, Ubuntu GTK/NSS/etc libs. Separate Windows guide; WSL guide added in v2.9.0. Prebuilt executables only buildable (natively or via Docker) for macOS and Linux; no official prebuilt binary or published Docker image found — [installation instructions](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/installingFRET/installationInstructions.md)
- A Dockerfile exists in the repo (v3.0.0 notes) and Docker-build issues were filed: #82 (v2.9.0, closed), #108 (closed 2025-01-06). Open install issues: #162 (WSL, missing fret-db dir, 2026-01-06), #158 (JSON project import, 2025-09-15), #165 (old deprecation messages/failure, 2026-03-19) — [issues search](https://github.com/NASA-SW-VnV/fret/issues)
- Issue #123 (closed 2025-02-28): "Fret database locked (lost?) if not shutdown properly" — single-user local DB; [issues](https://github.com/NASA-SW-VnV/fret/issues/123)

### Inferences
- Embedding in a Spec Kit repo means a heavy Node+Electron+native-module build; only the CLI/parser path is plausibly light.
- Maintenance is alive but small-team and release-sparse (about 1-2/yr); dependency pins (Electron 27, antlr4 4.8, React 16) are dated.

### Gaps
- Not verified: storage engine (PouchDB/LevelDB claim) and DB path; fetched package.json lacks pouchdb. Issue #162 hints at `~/Documents/fret-db`.
- No commit data after 2026-04-10 checked.
- No official Docker image on a registry found (not exhaustively searched).

## Headless / CLI / programmatic API

### Takeaway
A real CLI exists (since v2.9.0, 2024-05-23) with `list`, `realizability`, `formalize`. It runs via `npm run start-cli` from a cloned repo, not as an npm package. The parser (ANTLR JS) and `compile()` live in plain JS modules that the CLI imports without Electron.

### Cited Findings
- v2.9.0 notes: CLI supports realizability checking and "generating formalizations for a FRETish requirement"; import/export code was refactored from Node fs to download/upload Web APIs "for versatility (using FRET both as an Electron App and as a CLI)" — [v2.9.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.9.0)
- CLI doc: run from `fret/fret-electron` with `npm run start-cli -- <command> [options]`; helper script `fret/tools/Scripts/cli/fretcli` needs local edits. Commands: `list [project]`, `realizability [options] <project> <component>` (`--solver kind2|jkind`, `--timeout` default 900 s, `--diagnose`, `--json [file]`), `formalize [options] <fretish>` (`-l ft-inf|ft-fin|pt`, `-lang smv|lustre` for past time), global `--debug`. Example: `npm run --silent start-cli -- formalize -l ft-fin 'sw shall within 500 ticks satisfy x'` → `((F[0,500] x) | (F[0,499] LAST))` — [cli.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/cli/cli.md)
- CLI entry `app/cli/fretCLI.js` uses `commander`, delegates to `cliUtils.js`, `realizabilityCLI.js`, `formalizeCLI.js`, `listCLI.js`; no Electron import in that file — [fretCLI.js](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/cli/fretCLI.js)
- `formalizeCLI.js` imports only `compile` from `app/parser/FretSemantics.js` plus cliUtils; it picks `collectedSemantics` keys: ft-inf → `ftInfAUExpanded`, ft-fin → `ftExpanded`, pt → `ptExpanded` (SMV) or `CoCoSpecCode` (Lustre); on failure prints `parseErrors` — [formalizeCLI.js](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/cli/formalizeCLI.js)
- Parser dir `fret-electron/app/parser/` contains `Requirement.g4`, generated `RequirementLexer.js`/`RequirementParser.js`/`RequirementListener.js`, `FretSemantics.js` (`compile`), `SemanticsAnalyzer.js`, `SemanticsGenerator.js`, `CacheSemantics.js`, `semantics.json` (2.2 MB precomputed formula table), `probabilisticSemantics.json` (0.86 MB), `createSVG.js` (diagrams), `generateRequirement.js` — [parser dir](https://github.com/NASA-SW-VnV/fret/tree/master/fret-electron/app/parser)
- CLI is built by webpack (`build-cli`, `start-cli`; package.json). `start-cli` runs `./app/cli/fretCLI.main` with `HOT=1`; no npm `bin`, no published npm package for the parser (none found).
- Ogma (separate NASA Haskell tool) consumes FRET exports; see downstream section.

### Inferences
- A Spec Kit script could shell out to `npm run --silent start-cli -- formalize ... 'sentence'` to validate FRETish syntax and get MTL text. Needs a cloned+built FRET (Node 16-20 plus native deps). `formalize` takes one sentence and returns formula or error; machine-readable output (JSON) is available only for `realizability`.
- Because `FretSemantics.js` has no Electron import in `formalizeCLI.js`, it is likely requirable from plain Node after the webpack/babel build (ES module `import` syntax in source; not tested).

### Gaps
- Not tested by running; whether `FretSemantics.js` loads under plain Node without webpack is unconfirmed.
- Did not read cliUtils/realizabilityCLI/listCLI (does `list` need the DB path / Electron-free PouchDB?).
- No issue/discussion on batch import of requirements via CLI found (CLI has no import/export command).
- No forks extracting the parser located (not searched thoroughly).

## Data formats, import/export, glossary

### Takeaway
Projects are stored in a local DB; UI exports JSON (requirements only, or requirements + variables) and Markdown (requirements only); imports JSON (must match export structure) and CSV (column mapping dialog). The exact JSON schema was not documented in the pages I could fetch.

### Cited Findings
- Export dialog: choose one project or all; JSON with "requirements" or "requirements and variables"; Markdown exports requirements only; no CSV export mentioned; no schema documented on that page — [export.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/user-interface/exportImport/export.md)
- Import: CSV and JSON only. JSON must follow FRET's export format. CSV: map an ID column and a description column, choose project from a column, existing project or new project — [import.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/user-interface/exportImport/import.md)
- Requirement docs carry `semantics` with fields such as `ftExpanded`, `ptExpanded` (seen in source code) used by test generation — [testGenUtils.js search hit](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/model/testGenSupport/testGenUtils.js)
- Example case-study import file: `fret/caseStudies/FiniteStateMachine/FSM_reqts_and_vars.json` (from issue #158); case studies released in v2.9.0: Lift Plus Cruise, FSM, Liquid Mixer — [issue #158](https://github.com/NASA-SW-VnV/fret/issues/158), [v2.9.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.9.0)
- v2.9.1: export includes status data; corrupt JSON import gives an error; variable import/export since v2.7.0 — [v2.9.1](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.9.1)
- v3.0.0 LTLSIM traces import/export JSON and CSV; test cases export JSON — [v3.0.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.0.0)
- Variable mapping (Analysis Portal): set each variable's type (input/output/internal/function) and data type; internal variables get Lustre-syntax assignments; v3.0.0 added a "Complete" column. A Matlab/Simulink script generates the FRET glossary (v2.7.0) — [realizabilityManual](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/exports/realizabilityManual.md), [v2.7.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.7.0)

### Inferences
- A requirement record very likely has reqid, parent_reqid, project, rationale, fulltext, semantics{...}, fretish text and status, but I did not verify field names. Inspect `caseStudies/*.json` in a clone before building integration.

### Gaps
- JSON schema field list (reqid, project, fulltext, semantics, ptLTL/ftLTL) not confirmed from a primary file. Not fetched: caseStudies JSON, model/ DB code.
- CSV column semantics beyond ID and description not documented.

## FRETish language

### Takeaway
Grammar is `app/parser/Requirement.g4` (ANTLR4). `shall` is a fixed, case-insensitive reserved token; `must` is not in the grammar. Structure: scope? condition? component shall probability? timing? response.

### Cited Findings
- Top rule: structured `nasa` requirement or a `freeform` STRING; optional trailing period. Shape: scope, condition, `(component SHALL | SHALL component)`, optional probability, optional timing, `SATISFY` bool_expr — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4)
- Scope keywords: ONLY, EXCEPT, WHEN/IF, IN, DURING, UNLESS, WHILE, AFTER, BEFORE (mode or scope condition). Condition qualifiers: UPON, WHENEVER, WHEN, UNLESS, WHERE, IF; chained with AND/OR; optional IS TRUE/IS FALSE — same grammar file
- Timing: WITHIN or FOR duration; AFTER duration; UNTIL/BEFORE stop condition; AT THE FIRST/SAME/NEXT/LAST TIMEPOINT; IMMEDIATELY, INITIALLY, FINALLY, EVENTUALLY, ALWAYS, NEVER. Units: ticks, microseconds, milliseconds, seconds, minutes, hours — same grammar file
- `SHALL` is a keyword token, case-insensitive, appears exactly once; keywords declared before ID so they are reserved and cannot be identifiers. ID = starts with letter, then letters, digits, `_`, `.`, `%`; quoted STRING can also be an ID. Response bool_expr supports negation, and/or, implication, equivalence, if-then, comparisons, function-style identifiers — same grammar file
- Probability: `WITH PROBABILITY <relop> <number>` (v3.0.0); "finally" timing in v2.9.0; continual (non edge-triggered) conditions and NuSMV reserved-word checks in v2.8.0; `not in` scope must be preceded by `when` or `if` (v2.9.1) — release notes above
- Example formalization: `sw shall within 500 ticks satisfy x` (finite trace) → `((F[0,500] x) | (F[0,499] LAST))` — [cli.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/cli/cli.md)

### Inferences
- Using `MUST` requires editing Requirement.g4 and regenerating the parser (ANTLR 4.8 toolchain), or a preprocessing step `must → shall` in the Spec Kit script. Spec Kit style "MUST/SHOULD/MAY" (RFC 2119) maps only to `shall`; SHOULD/MAY have no FRETish equivalent.
- The FRETish grammar's single-sentence, single-component shape fits atomic EARS-like requirements; Spec Kit prose is mostly outside it (freeform fallback exists but yields no semantics).

### Gaps
- Official FRETish manual pages (404 at the guessed paths) not read; component-name restrictions beyond ID token not verified; the "fretishGrammar" docs folder exists but unread.

## Analysis and downstream tools

### Takeaway
FRET core (parse + LTL formalization) needs no external tools. Realizability, test generation, simulation and exports each need separate installs (Kind 2 / JKind, Z3, NuSMV, etc.). Ogma turns FRET JSON into Copilot monitors; R2U2 takes FRET's MLTL.

### Cited Findings
- Realizability: JKind (Java 11+, jkind.jar, jrealizability, jlustre2kind) or Kind 2 (latest supported v2.2.0; v2.3.0 NOT supported); Z3 required (latest known supported v4.14.1); AE-VAL for "JKind + MBP"; not supported on native Windows; known JKind/Z3 segfaults; leaving the tab resets results — [realizabilityManual](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/exports/realizabilityManual.md)
- Install doc: NuSMV needed for LTLSIM simulator (on PATH), JKind, Kind 2, Z3 all optional — [installation instructions](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/installingFRET/installationInstructions.md)
- Test case generation (v3.0.0): FLIP coverage metric; Kind 2 (past-time LTL) and NuSMV (future and past) engines; exports Lustre/SMV obligations and JSON tests — [v3.0.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.0.0)
- R2U2 MLTL output (v3.1.0) feeds the R2U2 C-monitor generator — [v3.1.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.1.0)
- Ogma: separate Haskell tool; search result states it reads a FRET JSON via `--fret-file-name` and generates a Copilot Haskell monitor (FretCopilot.hs), then Copilot generates C (fret.c/fret.h); commands named `fret-component-spec` and `fret-reqs-db` (Requirements Database); also cFS and ROS2 outputs — [web search summary citing NASA tutorial NTRS 20220009659](https://ntrs.nasa.gov/citations/20220009659), [Ogma repo](https://github.com/nasa/ogma)
- Caution: current ogma-cli README lists commands cfs, ros, fprime, diagram, structs and does not mention FRET; CHANGELOG (latest 1.17.0, 2026-11-21; cadence about every 2 months) has no FRET entries but mentions a `standalone` backend taking CSV/XLSX — [ogma-cli README](https://github.com/nasa/ogma/blob/master/ogma-cli/README.md), [CHANGELOG](https://raw.githubusercontent.com/nasa/ogma/master/ogma-cli/CHANGELOG.md). Whether the FRET commands still exist in current Ogma is unresolved (possibly folded into backends).
- CoCoSim / Kind2 contracts: earlier FRET versions generate CoCoSpec (`CoCoSpecCode` key, past-time Lustre) used for Simulink/CoCoSim contracts; confirmed only via the `CoCoSpecCode` key in formalizeCLI.js — [formalizeCLI.js](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/cli/formalizeCLI.js)

### Inferences
- A Spec Kit hook limited to `formalize` and syntax validation avoids all external solvers. Realizability needs Java/Z3/Kind2 and is a heavy CI addition; Windows native unsupported.

### Gaps
- Full export menu for CoCoSim, Kind2 contract files, SMV not read from docs (ExportingForAnalysis/analysis.md unread).
- Ogma FRET JSON schema and current subcommand status not verified.
- R2U2 integration details beyond release note not read.

## License and restrictions

### Takeaway
Apache 2.0 since v3.0.0 (March 2025); earlier versions were under the NASA Open Source Agreement (from my background knowledge, not verified here).

### Cited Findings
- package.json license Apache 2.0; README states Apache License 2.0; v3.0.0 notes "Adopted Apache 2.0 licensing" — [package.json](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/package.json), [v3.0.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.0.0)
- Requirement.g4 header also states Apache 2.0 (v3.0) — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4)
- v3.1.0 R2U2 feature contributed by Collins Aerospace under a Corporate CLA — [v3.1.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.1.0)

### Inferences
- Apache 2.0 permits vendoring or modifying the parser inside a project with attribution/NOTICE. Third-party tools (Kind 2, JKind, NuSMV LGPL, Z3 MIT, R2U2) have separate licenses; not checked.

### Gaps
- Export-control statements not found; license of dependencies not checked; prior NOSA licensing unverified.

## Adoption, user base, limitations

### Takeaway
Reported adoption evidence was not collected in depth (budget). Evidence found is case studies shipped with FRET and Ogma/R2U2 integrations; limitations come from the manuals and issue tracker.

### Cited Findings
- Case studies shipped: Lift Plus Cruise, FSM, Liquid Mixer (v2.9.0); Lockheed Martin challenge requirements added (v3.0.0); v2.8.0 notes: "Updated publication lists to include work with FRET by external researchers/users" — [v2.9.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.9.0), [v3.0.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v3.0.0), [v2.8.0](https://github.com/NASA-SW-VnV/fret/releases/tag/v2.8.0)
- Relevant literature surfaced by search (not read): Ogma/FRET tutorial NTRS 20220009659; "Why just FRET when you can Refactor?" arXiv 2202.05816; arXiv 2503.24040 (appears to mention Ogma/FRET JSON); FRET (software) on Wikipedia — [search results](https://ntrs.nasa.gov/citations/20220009659)
- Limitations: realizability restricted to System components with typed variables, assumptions experimental, Windows unsupported natively, Kind 2 2.3.0 unsupported (realizabilityManual); DB lock on unclean shutdown (#123); installation fragility (issues #162, #165, #108, #89) — links above

### Inferences
- FRET targets safety-critical aerospace/CPS verification, not general software specs; fit with LLM-driven Spec Kit prose is partial.

### Gaps
- User counts, industrial adoption stats, REFSQ 2020 / Giannakopoulou et al. papers not fetched; no 2024-26 external papers read.
