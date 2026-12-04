# FRET integration paths outside the GUI, EARS/FRETish correspondence, and lighter alternatives

Research date: 2026-12-04. Method: ~20 web/GitHub tool calls. Several PDFs (ARTEMIS ICSE'26, probabilistic-FRET arXiv 2512.15788) could not be text-extracted (no pdftotext); only abstracts/search snippets were used for them. Evidence and inference are separated per section.

## (a) Programmatic / headless / batch use of FRET and FRETish

### Takeaway
FRET ships its own official CLI (`fretcli`, Node, no Electron window) with three commands: `list`, `realizability`, `formalize`. It is the only first-party headless path found. `formalize` turns one FRETish sentence into MTL/pmLTL text; `realizability` needs an existing FRET project DB plus Kind2/JKind/Z3. Ogma (FRET -> Copilot monitors) is the documented downstream path, but its current FRET support could not be confirmed. No third-party wrappers, Docker CI recipes, or Python bindings were found.

### Cited Findings
- FRET repo layout: `fret-electron/` (app), `tools/` (contains `LTLSIM`, `Scripts`), `caseStudies/`. Latest release v3.1.0 published 2026-03-13; v3.0.0 2025-03-27; v2.9.1 2024-11-15 — [GitHub releases API](https://api.github.com/repos/NASA-SW-VnV/fret/releases), [README](https://github.com/NASA-SW-VnV/fret)
- `fretcli` source (commander.js) defines exactly: `list [project]`, `realizability <project> <component> [--solver kind2|jkind] [--timeout N (default 900)] [--diagnose] [--json [file]]`, `formalize '<fretish>' [-l ft-inf|ft-fin|pt] [-lang smv|lustre (pt only)]` — [fretCLI.js](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/cli/fretCLI.js)
- CLI doc: run via `npm run start-cli` under `fret/fret-electron`; pass options with `npm run start-cli --`; example `npm run --silent start-cli -- realizability --solver jkind --diagnose --timeout 200 Liquid_mixer liquid_mixer` prints REALIZABLE/UNREALIZABLE per connected component and lists conflicting requirement IDs (e.g. LM001, LM009). Helper shell script at `tools/Scripts/cli/fretcli` "requires further modification" — [cli.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/cli/cli.md)
- `formalize` logic choices: `ft-inf` (future-time MTL, infinite trace), `ft-fin` (finite trace), `pt` (past-time) — [cli.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/cli/cli.md)
- CLI is recent: `formalize` code restructured Feb–Mar 2024 (shipped v2.9.0, 2024-05-23); `fretCLI.js` last touched 2025-03-25 (license header) — [commits API](https://api.github.com/repos/NASA-SW-VnV/fret/commits?path=fret-electron/app/cli/fretCLI.js)
- `realizability` operates on projects already in FRET's database ("target project"), i.e. requirements must first be imported/created via the GUI (or its DB); a CLI `import` command does not exist in the command list — [fretCLI.js](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/cli/fretCLI.js). An open issue (#158, 2025-09-15) reports that importing the shipped FSM_reqts_and_vars.json via the GUI did not make the project show up — [GitHub issues search](https://github.com/NASA-SW-VnV/fret/issues/158)
- Parser is a standalone ANTLR4 grammar (`app/parser/Requirement.g4`) plus JS (`SemanticsAnalyzer.js`, `SemanticsGenerator.js`, `semantics.json`, `probabilisticSemantics.json`) — reusable as a Node library in principle — [parser dir](https://api.github.com/repos/NASA-SW-VnV/fret/contents/fret-electron/app/parser)
- Install requirements: Node v16.16–v20.19, Python 3.10–3.13, gcc/g++/make; Ubuntu needs GTK/NSS/etc. libs (Electron); optional NuSMV, JKind, Kind 2 (2.3.0 unsupported), Z3. Docker/native executable build documented at `buildingExecutables.md`. `npm run build` also builds the CLI (`build-cli`) — [installationInstructions.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/installingFRET/installationInstructions.md), [package.json](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/package.json)
- FRET repo's own tests use Playwright (`playwright.config.js`) and `npm test sem|e2e`; there is a semantics test target (`test-all` runs `test sem`) — [package.json](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/package.json)
- Ogma (NASA, Haskell) generates Copilot runtime monitors (hard real-time C99) from requirements; modes: standalone Copilot, cFS apps, ROS 2 monitor packages. Introduced in NASA report/TACAS 2022 as "bridge between FRET and Copilot." Example: `test_component shall satisfy (input_signal <= 5)` -> Copilot spec — [Hackage ogma-cli](https://hackage.haskell.org/package/ogma-cli), [NTRS 20220000049](https://ntrs.nasa.gov/citations/20220000049), [Springer TACAS 2022](https://link.springer.com/10.1007/978-3-030-99524-9_21)
- Ogma version drift: ogma-cli 1.4.1 listed `fret-reqs-db` and `ros`; the current Hackage page (v1.17.0, uploaded 2026-11-22) lists subcommands `overview, search, structs, handlers, cfs, fprime, ros, standalone, diagram, report` and no `fret-*` command; the nasa/ogma README fetched also does not mention FRET — [Hackage 1.4.1 listing](https://hackage-content-origin.haskell.org/package/ogma-cli-1.4.1), [Hackage current](https://hackage.haskell.org/package/ogma-cli), [nasa/ogma](https://github.com/nasa/ogma)
- FRET -> ROS 2 monitoring pipeline paper (FRET -> Ogma -> Copilot -> ROS2) — [arXiv 2209.14030](https://arxiv.org/pdf/2209.14030); FRET -> Copilot for ICAROUS flight monitoring — [arXiv 2012.03745](https://arxiv.org/pdf/2012.03745)
- Other downstream FRET pipelines in literature: FRET -> PLCverif (NFM 2023) — [NTRS 20220019339](https://ntrs.nasa.gov/api/citations/20220019339/downloads/FINAL%20NFM23_NASA_FRET_PLCverif.pdf); FRET -> compositional proofs (CPP 2022) — [Conrad et al.](https://shemesh.larc.nasa.gov/fm/papers/CPP2022-CTGPD-draft.pdf); FRET requirements-based test generation with coverage metric (NFM 2025) — [NTRS 20250002869](https://ntrs.nasa.gov/api/citations/20250002869/downloads/nfm25_46.pdf); FRET tutorial chapter (Springer, 2026) — [Springer](https://link.springer.com/chapter/10.1007/978-3-032-26220-2_21) (paywalled; not read)
- Searches for FRET headless/CI/Docker wrappers/forks returned nothing relevant (results were other tools). One closed issue "Docker build issue for v2.9.0 - import error" (#82, 2024-06-15) shows Docker is used but unreliable — [issues search](https://github.com/NASA-SW-VnV/fret/issues?q=docker)

### Inferences
- A CI step `fretcli formalize '<sentence>'` is feasible as a pure syntax/semantics gate (exit code/stdout) without any GUI or DB; parseable-FRETish check is the cheapest FRET-in-CI use. (Inference from source; not tested here.)
- Realizability/conflict checks in CI need a FRET project DB (state in the user's FRET data dir, imported from JSON) plus solvers; this is a materially heavier setup than `formalize`. Bootstrapping the DB headlessly is undocumented (inference from absence of an import command).
- Ogma's FRET support may have been removed or restructured; treat the FRET -> Copilot path as unverified until `ogma --help` of the current release is checked.

### Gaps
- Not tested: actually running `fretcli` in a container; Electron-dependent native modules may still require system libs even for CLI.
- Ogma current FRET input support unresolved (Hackage page vs 2022 papers conflict).
- No evidence found of third-party forks/wrappers/pip/npm packages for FRET semantics.
- FRET JSON import format schema not inspected.

## (b) EARS <-> FRETish correspondence

### Takeaway
No paper found compares EARS and FRETish directly. From the FRETish grammar, EARS maps well structurally: both are `[scope/condition] <component> shall <response>`. FRETish adds explicit scope (mode), a timing field, and probability; EARS "Where" (optional feature) has no dedicated FRETish construct, though FRETish accepts `where` as a condition qualifier word. "shall" is mandatory (grammar requires SHALL); "MUST" would need rewriting.

### Cited Findings
- FRETish grammar: `nasa : (scope)? (reqt_condition)? (component SHALL | SHALL component) (probability)? (timing)? response`; `response : SATISFY post_condition` — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4)
- Condition qualifier words: `UPON | WHENEVER | WHEN | UNLESS | WHERE | IF`; further conditions joined with AND/OR; `IS TRUE/FALSE` suffix allowed — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4)
- Scope forms: `in/during <mode>`, `while <bool_expr>`, `after/before <mode|cond>`, `only in/while/after/before`, `except ...`, `unless in <mode>`; "while was introduced because we can't have when/if/unless scope_condition" — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4)
- Timing options: `within N unit`, `for N unit`, `after N unit`, `until <cond>`, `before <cond>`, `at the first/same/next/last timepoint`, `immediately`, `initially`, `finally`, `eventually`, `always`; optional `with probability <op> <num>` (v3.0.0 probabilistic extension) — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4), [arXiv 2512.15788 abstract](https://arxiv.org/abs/2512.15788)
- Response is only `shall satisfy <boolean expression>`; the sentence is not free-form verbs. A `freeform` alternative (STRING) exists in the grammar for unformalized text — [Requirement.g4](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/app/parser/Requirement.g4)
- FRETish fields: scope, condition, component, shall, timing, response; component and response required (another source says three mandatory fields, counting `shall`) — [Springer 2024 template benchmark](https://link.springer.com/article/10.1007/s00766-024-00427-0) (via search summary), [search snippet on 2026 FRET tutorial](https://link.springer.com/chapter/10.1007/978-3-032-26220-2_21)
- 2024 benchmark of template systems (EARS, Adv-EARS, Boilerplates, MASTeR, SPIDER) did not include FRETish (selected early 2020); no conclusive best template; templates need substantial training — [Requirements Engineering journal 2024](https://link.springer.com/article/10.1007/s00766-024-00427-0)
- EARS-CTRL (Lucio, Rahman, Cheng, Mavin; NFM 2017): EARS requirements -> LTL -> realizability check/controller synthesis via GR(1); repo built on MPS/mbeddr + Matlab/Simulink — [fortiss](https://fortiss.org/ergebnisse/publikationen/details/just-formal-enough-automated-analysis-of-ears-requirements), [GitHub](https://github.com/levilucio/EARS-CTRL)

### Inferences (my mapping from the grammar; not from a source)
| EARS pattern | FRETish form | Note |
|---|---|---|
| Ubiquitous: "The system SHALL X" | `system shall always satisfy X` | `always` makes G explicit; without timing FRET defaults apply (default is "always" in scope; check manual) |
| Event: "When E, the system SHALL R" | `when E system shall satisfy R` (add `immediately` or `within N ms`) | EARS gives no timing; FRET semantics for a bare response is "at the first timepoint"-style; choose timing explicitly |
| State: "While S, the system SHALL R" | `while S system shall satisfy R` (scope) | `while` is scope in FRET, so `while S` + `when E` composes cleanly |
| Unwanted: "If T, then the system SHALL R" | `if T system shall satisfy R` | `if`/`when` are treated as condition triggers; "then" not in grammar -> drop "then" |
| Optional feature: "Where F, the system SHALL R" | `where F system shall ...` accepted as condition qualifier word, but semantics = trigger-like condition, not a static configuration guard | Safer: encode F as a Boolean variable in a `while`/`always` guard |
| Complex: "While S, when E, the system SHALL R" | `while S when E system shall satisfy R` | grammar order is scope then condition |
- "System MUST ..." -> "shall" is required by the grammar; a mechanical `MUST` -> `shall` rewrite and `<component>` name token (no spaces; identifiers) are needed. Response must be a Boolean expression over variables (e.g. `output = 1`), so prose responses ("display a message") need variable abstraction. (Inference from grammar.)
- Explicit timing missing in EARS -> timing semantics must be chosen per requirement (what FRET calls "timing"); this is the main added burden.

### Gaps
- No published EARS-vs-FRETish mapping; table above is untested against FRET's actual semantics output (could be verified with `fretcli formalize`).
- Exact default timing semantics when `timing` is omitted not read from `semantics.json`.

## (c) LLM + FRET work

### Takeaway
Direct LLM-to-FRETish work exists but is thin. ARTEMIS (ICSE 2026; includes FRET authors Mavridou and Katis) uses LLMs to translate NL to temporal logic with FRETish as an intermediate and a validation step using distinguishing traces. A Dec 2025 FRET-team paper reports (via search summary) that going through FRETish improves accuracy over direct NL -> logic. Related LLM-to-LTL work (nl2spec, Req2LTL) is independent of FRET.

### Cited Findings
- ARTEMIS: Mendoza, Mavridou, Katis, Trippel, "Automating Requirements Formalization: Using LLMs and Low-Complexity Distinguishing Traces for Semantic Validation," ICSE '26, Rio, April 12–18 2026, doi 10.1145/3744916.3787815; generate-and-validate; FRETish used as demonstrated intermediate representation — [PDF](https://cs.stanford.edu/~trippel/pubs/mendoza_ICSE26.pdf) (details via search summary; PDF not extracted)
- Mavridou et al., "Automated Formalization of Probabilistic Requirements from Structured Natural Language," arXiv 2512.15788 (Dec 2025): extends FRETish with probability, compositional translation to probabilistic temporal logic, validation framework, formal proof; implemented in FRET v3.0.0. The claim that going via FRETish "significantly improved" accuracy vs direct translation came from a search-engine summary and was NOT verified in the paper body — [arXiv](https://arxiv.org/abs/2512.15788)
- nl2spec (CAV 2023): LLM NL -> LTL with decomposition into sub-translations and interactive disambiguation — [arXiv 2303.04864](https://arxiv.org/abs/2303.04864); follow-up Mendoza et al. FMCAD 2024 pairs LLMs with model checkers — [PDF](https://cs.stanford.edu/people/trippel/pubs/mendoza_FMCAD24.pdf)
- Req2LTL (arXiv 2512.17334, Dec 2025): NL software requirements -> LTL via intermediate "OnionL" and hierarchical decomposition with LLMs — [arXiv](https://arxiv.org/html/2512.17334v1)
- Searches for "FRET with GPT"/LLM-generated FRETish evaluations found no dedicated paper beyond the above.

### Inferences
- Practical LLM-assist loop available now: LLM drafts FRETish from EARS -> `fretcli formalize` as syntax/semantics validator (fail -> retry) -> human reviews the natural-language semantics/diagram. The CLI acts as the "grammar oracle." (My design inference; ARTEMIS is the research analogue.)
- LLM output validity is unreliable without a validator; ARTEMIS-style semantic validation (distinguishing traces) is a research prototype, not a package.

### Gaps
- ARTEMIS accuracy numbers and whether code is released: not obtained.
- Whether 2512.15788's accuracy comparison actually exists: unverified.

## (d) Checks enabled by FRETish/LTL: with and without a system model

### Takeaway
Realizability and conflict detection (and LTL satisfiability/consistency) work on requirements alone, with variable types declared, no Simulink/Lustre model. Runtime monitors, simulation, and test generation need only variable mappings to signals; model-based verification (CoCoSim/Kind2 against a Simulink/Lustre model) needs the model.

### Cited Findings
- FRET CLI/GUI realizability checking: per system component, solvers Kind2/JKind; supports diagnosis of conflicting requirement sets; compositional by connected component — [cli.md](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/cli/cli.md); manual: [NTRS TM-20220007510](https://ntrs.nasa.gov/api/citations/20220007510/downloads/TechnicalReport__FRET_Realizability_Checking.pdf)
- Realizability is checked for reactive-synthesis fragment (requirements must fit the supported fragment; timing bounds are expanded to discrete steps) — [NTRS TM-20220007510](https://ntrs.nasa.gov/api/citations/20220007510/downloads/TechnicalReport__FRET_Realizability_Checking.pdf) (not read in detail; claim from tool structure only)
- README: FRET offers "built-in consistency checking mechanisms to detect conflicts" and requirement-based test generation with coverage metric — [README](https://github.com/NASA-SW-VnV/fret)
- LTLSIM (NuSMV-based) simulator lives in `tools/LTLSIM`; requires NuSMV on PATH — [installation instructions](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/installingFRET/installationInstructions.md)
- Runtime monitors: Ogma/Copilot (C99), ROS 2 packages — see (a).
- Known solver pain: NPEs in realizability (#149, 2025-05), NuSMV 2.7 incompatibility (#147, 2025-04), JKind termination (#156, closed 2025-09), unresponsive app on unrealizable diagnosis (#99) — [issues](https://github.com/NASA-SW-VnV/fret/issues)

### Inferences
- For a software project with no Simulink/Lustre model, the useful subset is: (1) FRETish parse/formalize gate, (2) realizability + conflict diagnosis over declared variables, (3) generated monitors/oracles over event logs. Model-conformance checking is out of reach without a model.
- Realizability of requirements about application-level behavior (e.g. "System MUST return 404") is usually vacuous or uninformative unless inputs/outputs are modeled as Boolean/numeric signals. Value is highest for state-machine/mode-style and timing-style requirements. (Inference.)

### Gaps
- No evidence of FRET being used on a non-embedded/web-service software project.
- Did not verify which FRETish features fall outside the realizability fragment.

## (e) Lightweight alternatives

### Takeaway
Cheapest path with similar value: hand-written or LLM-drafted LTL checked with Spot (consistency/satisfiability, monitor automata) plus Hypothesis/property-based tests per requirement. Kiro already ships EARS -> PBT. EARS-CTRL/Spectra are heavier and dated or niche.

### Cited Findings
- Spot: C++ lib with Python bindings and CLI; `ltl2tgba -M -D` builds deterministic monitor (HOA output); Python `spot.translate('!F(red & X(yellow))','monitor','det')`; `ltlfilt --safety` tests monitorability (safety); LTLf via `ltlfilt --from-ltlf` / `from_ltlf` + `to_finite`; Spot provides automata, not an event-feeding runtime loop (must write own stepping) — [Spot tut11](https://spot.lrde.epita.fr/tut11.html), [tut12](https://spot.lrde.epita.fr/tut12.html), [ltl2tgba](https://spot.lre.epita.fr/man/ltl2tgba.1.html)
- Kiro: "extracts properties from your EARS-formatted requirements," decides which are testable, links each property to requirement and task; example: "THE System SHALL allow authenticated users to view active car listings" -> property over all authenticated users and active listings. PBT "provides evidence of correctness, not a proof"; weak/wrong properties pass; external-service or non-deterministic requirements may need mocking or example tests — [Kiro correctness docs](https://kiro.dev/docs/specs/correctness/)
- Kiro blog says properties are translated to PBTs using Hypothesis (per search result snippet; the docs page itself does not mention Hypothesis; one Kiro post used fast-check for TypeScript) — [Kiro blog](https://kiro.dev/blog/property-based-testing/)
- EARS-CTRL: EARS -> LTL -> GR(1) realizability/synthesis; MPS/mbeddr + Matlab tooling from 2017, likely dated. Spectra: GR(1) language/synthesizer, no probabilistic/timed requirements — [fortiss](https://fortiss.org/ergebnisse/publikationen/details/just-formal-enough-automated-analysis-of-ears-requirements), [arXiv 2404.17834](https://arxiv.org/html/2404.17834v1)
- nl2spec: NL -> LTL via LLM with interactive review (see (c)).
- LTLf monitoring theory: [arXiv 1405.0054](https://arxiv.org/pdf/1405.0054). I found no maintained Python LTLf runtime-monitor library in search results.

### Inferences (effort/dependency, rough, mine)
- Spot route: `apt/conda install spot` + Python; per requirement write one LTL line; `ltlfilt`/`spot.translate` for satisfiability of the conjunction (conflict detection) and monitor generation. No GUI, no DB, no Java/Node. Needs LTL literacy; LLM can draft LTL and Spot validates syntax. Fastest to automate in CI.
- Hypothesis route: no formal logic at all; per-requirement property test; covers behavior checking against actual code (which FRET/LTL does not do without a model). Weakness: no cross-requirement conflict detection.
- FRET route: strongest cross-requirement checking with human-readable semantics, but heaviest install, GUI-centered project state, and explicit timing/variable modeling.
- nuXmv/NuSMV: used by FRET's simulator; nuXmv license is non-commercial/restricted (not verified here).

### Gaps
- No sourced effort numbers (hours/person-days) for any alternative.
- nuXmv licensing, Spectra tooling status in 2026 not verified.

## (f) Adoption effort, learning curve, pain points

### Takeaway
Reported pain is mostly installation (Electron/native deps, NuSMV, solver versions) and solver stability. No quantified learning-curve or effort data for FRET found.

### Cited Findings
- 24 issues matched "command line / headless / CLI / docker" search; titles dominated by install/solver problems: "Unsuccessful installation" (#16, 2020), "Installation on Mac M1 ... webpack/native dependency errors" (#53, 2023), "Electron GPU initialization fails on Ubuntu 22.04" (#46, 2023), "Error on Install: regex.h no such file" (#50), "Unable to build FRET" (#89, 2024), "Installation fails" (#85, 2024), "Issue with the fret-install script" (#145, 2025-04, open), "Very old deprecation messages during installation, and a failure" (#165, 2026-03-19, open) — [GitHub issues search](https://github.com/NASA-SW-VnV/fret/issues)
- Solver issues: NuSMV 2.7 compat (#147 open), NPEs in realizability (#149 open) — [issues](https://github.com/NASA-SW-VnV/fret/issues)
- Dependency pinning: Node 16.16–20.19, Python 3.10–3.13, Kind 2 not 2.3.0 — [install doc](https://raw.githubusercontent.com/NASA-SW-VnV/fret/master/fret-electron/docs/_media/installingFRET/installationInstructions.md)
- Maintainers want discussion before new issues and require a CLA for contributions (relevant to forking/upstreaming) — [README](https://github.com/NASA-SW-VnV/fret)
- Template systems generally require substantial prior training (43-participant experiment) — [RE journal 2024](https://link.springer.com/article/10.1007/s00766-024-00427-0)
- Case studies in literature (aircraft engine controller, arXiv 2112.04251; 2110.09277; "Retuning FRETish requirements" arXiv 2202.05816) describe the need to refine/refactor requirements and variable naming during formalization — [arXiv 2112.04251](https://arxiv.org/pdf/2112.04251), [arXiv 2202.05816](https://arxiv.org/pdf/2202.05816) (titles only; contents not read)

### Inferences
- Timing semantics and variable mapping (each noun phrase -> typed Boolean/number signal) are the main conceptual overhead for EARS authors; installation is the main operational overhead.
- Active maintenance (release 2026-03, issues answered) lowers abandonment risk, but several install/solver issues are still open.

### Gaps
- No time-to-proficiency, effort, or survey data located.
- Did not read GitHub Discussions.
