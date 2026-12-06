# Formalizing Natural-Language Requirements (EARS, FRETish) into Temporal Logic and Checkable Specs

Research date: 2026-12-04. Method note: findings come from web-search summaries plus fetched abstracts/HTML. Several PDFs (nl2spec, Mendoza FMCAD 2024, RE2020 FRET case study) could not be text-extracted, so their numbers were NOT retrieved. Tool budget was exhausted before follow-ups.

## How do EARS patterns map to temporal logic (published mappings, EARS-CTRL, etc.)?

### Takeaway
No published, explicit "EARS pattern -> LTL/MTL" table was found. The closest published work is EARS-CTRL (EARS -> synthesized controllers, via GR(1)-style realizability) and FRETish (a EARS-like language with a formal pmMTL semantics). The mapping below is therefore inference.

### Cited Findings
- EARS-CTRL (Lúcio, Rahman, bin Abid, Mavin; MODELS 2017 demo) takes EARS requirements and synthesizes/validates controller software, with Simulink simulation or test-case generation; EARS originated at Rolls-Royce. — [fortiss](https://www.fortiss.org/en/results/scientific-publications/details/ears-ctrlbuilding-and-verifying-controllers-for-dummies); [researchr](https://researchr.org/publication/LucioRAM17)
- "Just Formal Enough?" (NFM 2017): projectional editor with a glossary of controller terms keeps requirements well-formed; a controller-synthesis tool checks realizability, and when realizable synthesizes a synchronous dataflow controller. — [fortiss](https://fortiss.org/ergebnisse/publikationen/details/just-formal-enough-automated-analysis-of-ears-requirements)
- EARS-CTRL implementation is MPS/mbeddr-based and needs MATLAB/Simulink R2017a. — [GitHub](https://github.com/levilucio/EARS-CTRL)
- A 2024 paper (Reich and Schweiger) lists EARS extensions: EARS-CTRL, Parametrized Safety Requirements templates, Adv-EARS. — [arXiv 2404.17338](https://www.arxiv.org/pdf/2404.17338)
- Classic pattern->LTL basis: Dwyer-style Specification Pattern System (Universality, Absence, Existence, Precedence, Response x scopes) with LTL per pattern; Salamah/Kreinovich/Gates extend to composite propositions with proofs. — [UTEP tr07-15d](https://www.cs.utep.edu/vladik/2007/tr07-15d.pdf); [UTEP J5](https://www.cs.utep.edu/isalamah/publications/J5.pdf)

### Inferences
- Plausible mapping (NOT from a source; derived from EARS semantics and SPS): Ubiquitous "System MUST R" -> G(R). State-driven "While S, MUST R" -> G(S -> R) (invariant under a state). Event-driven "When E, MUST R" -> G(E -> R) (same step) or G(E -> F R) / G(E -> F[0,t] R) (response, MTL if bounded). Unwanted behavior "If E, then MUST R" -> same shape as When, with E a fault/trigger. Optional "Where F, MUST R" -> feature flag as a parameter/assumption: F -> G(R), F being constant. Complex (While S, When E) -> G((S & E) -> R).
- "MUST" in this project's convention is equivalent to "shall" (obligation); map identically.
- Key design choice a mapping must fix: same-step vs eventual response, and whether triggers are edge ("becomes true") or level. FRET resolves this with explicit timing fields (see below).

### Gaps
- No peer-reviewed EARS-to-LTL table found; EARS-CTRL pattern list and its formal semantics were not retrieved (search only returned abstracts).
- Mavin et al. original EARS papers were not searched.

## NASA FRET and FRETish

### Takeaway
FRETish is a EARS-inspired structured language (scope, condition, component, shall, timing, response) with a formally proven compositional semantics into future- and past-time metric temporal logic, exporting to CoCoSim, Kind2 and Copilot runtime monitors.

### Cited Findings
- FRET formalizes FRETish in pure future-time and pure past-time MTL, then Lustre; outputs formulas for NuSMV and CoCoSpec. Semantics is determined by four field types: scope, condition, timing, response; formulas built compositionally per template. — [Springer ch. 10.1007/978-3-030-44429-7_2](https://rd.springer.com/chapter/10.1007/978-3-030-44429-7_2); [CPP2022 paper](https://shemesh.larc.nasa.gov/people/amd/publications/CPP2022-Comp-Framework-FRETish.pdf)
- Past-time operators: Y (previous), O (once), H (historically), S (since), SI (since inclusive). — [RE2020 case study](https://ntrs.nasa.gov/api/citations/20205000433/downloads/RE2020__CaseStudyPaperDimitraVersion%20(5).pdf)
- Conrad, Titolo, Giannakopoulou, Pressburger, Dutle (arXiv Jan 2022): new denotational semantics for FRETish and a PVS-checked proof that FRET's generated temporal formulas are semantically equivalent to the requirements. — [arXiv 2201.03641](https://arxiv.org/abs/2201.03641)
- Export paths (NASA tutorial): model-check Simulink via CoCoSim; Lustre via Kind2; runtime monitoring via Copilot. Ogma command `ogma fret-component-spec --cocospec` converts FRET JSON into a Copilot Haskell file the user must modify; monitors compile to hard-real-time C99. — [NFM22 tutorial](https://ntrs.nasa.gov/api/citations/20220007610/downloads/NFM22Tutorialv5.pdf); [Springer, Automated Translation of NL Requirements to Runtime Monitors](https://link.springer.com/10.1007/978-3-030-99524-9_21); [Ogma mirror](https://github.com/classicvalues/ogma)
- ROS2 monitoring from FRET requirements to autonomous robots. — [arXiv 2209.14030](https://arxiv.org/pdf/2209.14030)
- FRET extended to probabilistic requirements (Mavridou, Farrell, Vazquez, Pressburger, Wang, Calinescu, Fisher; Dec 2025): new probability field and "holding" condition raise template keys from 160 to 560; compositional translation to PCTL* via SALT, PRISM output; validated with random DTMCs and a FRET-based oracle. Expressibility (not accuracy): 334/391 collected requirements (~85%) expressible; Set1 108/133, Set2 175/199, Set3 30/38, Set4 21/21; top five template keys cover 69.8%. Unsupported: bounded until, intervals other than [0,N], nested probabilities/temporal operators (44 of 57 inherited from classic FRET). Industry partner review: ~30 hours over several months; they report a short learning period needed, especially for modes and conditions. — [arXiv 2512.15788 (HTML)](https://arxiv.org/html/2512.15788)
- Authors of that paper report that going through FRETish before temporal logic improved LLM output vs one-step translation (single-project observation, per search summary, not verified in the full text). — [arXiv 2512.15788](https://arxiv.org/pdf/2512.15788)
- A comparative LLM study (Claude, ChatGPT, Llama) describes FRET-CoCoSim as the most advanced toolchain for aerospace requirement-to-verification. — [arXiv 2507.04857](https://arxiv.org/html/2507.04857v1)

### Inferences
- FRETish ~ EARS plus explicit scope (before/after/in/only-in modes), timing (immediately, within N, until, always, eventually) and a proof-backed semantics; it fills the same-step/eventual ambiguity EARS leaves open.
- For this project: writing "System MUST" requirements in a FRETish-compatible shape (condition, component, response, timing) would make them mechanically exportable.

### Gaps
- Exact FRETish timing-to-formula table and the Lockheed Martin challenge results (RE2020 case study) not retrieved: PDF redirected/unreadable.
- Adoption numbers (users, projects) not found.
- No direct FRETish vs EARS comparison paper found.

## Other tools and LLM approaches (nl2spec, NL2TL, Req2LTL, LTLGuard, SynthTL, etc.)

### Takeaway
Many LLM pipelines exist; the strongest pattern is LLM for decomposition plus deterministic/formal back end plus human or model-checker validation.

### Cited Findings
- nl2spec (Cosler, Hahn, Mendoza, Schmitt, Trippel; arXiv 8 Mar 2023, CAV 2023): LLM translates NL to temporal logic, maps sub-formulas to NL fragments, user can add/delete/edit sub-translations; open-source web UI; user study produced a "challenging dataset". Accuracy numbers not retrieved. — [arXiv 2303.04864](https://arxiv.org/abs/2303.04864)
- NL2TL (Chen et al., EMNLP 2023, STL): fine-tuned model reports >95% accuracy with <10% training data; GPT-4 got 77.7% on a 300-sample ad-hoc test. — [arXiv 2305.07766](https://arxiv.org/pdf/2305.07766)
- Mendoza, Hahn, Trippel, FMCAD 2024, "Translating NL to Temporal Logics with LLMs and Model Checkers" (SynthTL): uses model checking to judge candidates and find inconsistent sub-trees; claims largest LLM-assisted NL-to-TL case study to date; targets LTL/PSL/SVA hardware specs. Numbers not retrieved. — [PDF](https://cs.stanford.edu/people/trippel/pubs/mendoza_FMCAD24.pdf); [search snippet source](https://arxiv.org/pdf/2303.04864)
- Req2LTL / OnionL (arXiv 2512.17334, Dec 2025): LLM does semantic decomposition into hierarchical IR, rule-based synthesis yields LTL; 88.4% semantic accuracy, 100% syntactic correctness; per search summary on 112 aerospace requirements from two systems (count not confirmed on fetched page); authors say LLMs handle atomic propositions well but struggle with global logical structure. — [arXiv 2512.17334](https://arxiv.org/abs/2512.17334)
- LTLGuard (arXiv 2603.05728, 2026): compact open-weight models (4B-14B) with human-in-the-loop disambiguation; smaller models less reliable on logic-heavy translation. — [arXiv 2603.05728](https://arxiv.org/html/2603.05728v1)
- GraFT (Dec 2025): reports prior approaches limited to ~70% on hard cases; claims +5.49% average end-to-end accuracy over SOTA. — [arXiv 2512.16814](https://arxiv.org/pdf/2512.16814)
- Agentic pipeline to UPPAAL SMC queries (Tagliaferro, Guindani, Lestingi, Rossi; Apr 2026; gemini-3.1-pro-preview, temp 0.1): 71 ground-truth requirements; verifiability classification 88.7% accuracy; query translation 95.8% compile (69/72), exact match 34.7% (25/72), LLM-judged semantic equivalence 77.8% (56/72). — [arXiv 2604.18228](https://arxiv.org/html/2604.18228v1)
- Unstructured-to-LTL (arXiv 2608.06287) and an aerospace IP-component case study (arXiv 2404.00795: standardize/refine requirements, then map to LTL) surfaced but were not read. — [2608.06287](https://arxiv.org/pdf/2608.06287); [2404.00795](https://arxiv.org/pdf/2404.00795)
- Not covered/not found: Lang2LTL, IBM NL2LTL, nl2ctl, Req2Spec, SpecGen, Spectra/GR(1) from structured requirements (no sources retrieved).

### Inferences
- Reported numbers are not comparable (different datasets, metrics, judges).
- Neuro-symbolic split (LLM extracts structure; deterministic rules emit formula) outperforms free-form generation in the evidence above.

### Gaps
- Lang2LTL, NL2LTL (IBM), nl2ctl, Req2Spec, SpecGen, Spectra: not researched (call budget).
- nl2spec and SynthTL accuracy numbers: PDFs unreadable.

## Accuracy evidence and failure modes; human-in-the-loop

### Takeaway
Syntax is easy, semantics is hard: LLM direct NL->LTL equivalence can be as low as ~24% on tricky benchmarks, 70-90% on curated or structured pipelines; temporal scope and operator confusion dominate errors.

### Cited Findings
- Danso, Hasan, Balasubramanian, Chowdhury (arXiv 2604.07321, SecDev '26): GPT-3.5-Turbo, GPT-4o, GPT-4o-Mini, Gemini-1.5-Flash/Pro, Gemini-2.5-Flash, Claude-3.5-Sonnet; NuSMV as oracle. NL->future-LTL semantic equivalence averaged 24.37% across settings (Little Tricky Logic, 306 items: 23.9%; Textbook, 141 items: 24.8%); syntactic validity ~49-50%; Python-AST interface >61% for strongest models; past-LTL equivalence 69-72% with Python vs 59-63% text; security subset (56 items) equivalence 37.5-59.4% with atomic propositions given. The fetched summary flagged internal inconsistencies between text and tables; verify before citing. — [arXiv 2604.07321](https://arxiv.org/html/2604.07321v1)
- Failure modes from that study: operator mis-scoping/nesting (dominant), G/F swaps, Y/H confusion in past-LTL, over- and under-specification, compound sentences treated as one atomic proposition. — same source
- Agentic extraction study: omitted prerequisites, hallucinated plausible-but-unstated constraints, abstraction-level mismatch; exact-match scoring underestimates (34.7% exact vs 77.8% LLM-judged). No human review in the pipeline. — [arXiv 2604.18228](https://arxiv.org/html/2604.18228v1)
- Human oversight and high-quality requirement documents still needed; models misread specs. — [arXiv 2507.04857](https://arxiv.org/html/2507.04857v1)
- Human-in-the-loop mechanisms: nl2spec sub-formula editing; LTLGuard disambiguation; SynthTL model-checker based search; critique that other approaches rely on a human validating final output. — sources above

### Inferences
- Ambiguity (same-step vs eventual, edge vs level, implicit assumptions) is the root cause; a controlled language (EARS/FRETish) removes it before the LLM step.
- Validate LLM output via round-trip back-translation, model checker equivalence against hand-written formulas, and trace examples.

### Gaps
- No study found comparing LLM accuracy on EARS-formatted versus free-text inputs with the same requirements.
- Dates/models for Req2LTL not confirmed.

## Linking formalized requirements to test generation and runtime monitors

### Takeaway
Monitors are well supported (FRET->Ogma->Copilot, ROS2 monitors); test generation is thinner: EARS-CTRL mentions test-case generation from Simulink validation; nothing found for property-based tests.

### Cited Findings
- FRET -> Ogma -> Copilot C99 monitors, ROS2 monitors. — [Springer](https://link.springer.com/10.1007/978-3-030-99524-9_21); [arXiv 2209.14030](https://arxiv.org/pdf/2209.14030)
- EARS-CTRL validation supports step-by-step simulation or test-case generation. — [fortiss](https://www.fortiss.org/en/results/scientific-publications/details/ears-ctrlbuilding-and-verifying-controllers-for-dummies)
- No source found for FRET-generated tests. — search result noted by researcher

### Inferences
- G(E -> R)-style response and invariant properties translate directly to property-based test oracles (generate traces, assert the property) and to runtime assertions; Unwanted-behavior/State-driven requirements yield "never" and invariant checks.

### Gaps
- Requirements-based testing from FRET (e.g., MC/DC test generation), property-based test literature: not found.
