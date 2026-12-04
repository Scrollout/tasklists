# Practical formal / lightweight-formal tooling and cost-benefit for spec-driven development with LLM agents

Note: dates are as reported by the fetched pages. Some arXiv IDs (26xx) are 2026 preprints; I saw only abstracts/snippets for most. Search-tool summaries were cross-checked by direct fetch only where marked "fetched".

## 1. Does AWS Kiro (EARS) generate property-based tests or formal checks from requirements?

### Takeaway
Yes for PBT, no for formal checks. Kiro extracts properties from EARS requirements and generates Hypothesis tests (IDE only, optional, Nov 2025). Kiro's own docs explicitly say this is "not formal verification." All evidence here is vendor material.

### Cited Findings
- Kiro docs: PBT "extracts properties from your EARS-formatted requirements," runs generated random inputs; failing inputs are shrunk; Kiro can offer to fix spec, implementation, or test. Properties are extracted in the design phase and PBTs run during task execution. "PBTs are optional by default." Capability table lists PBT as IDE-only (not CLI/Web/Mobile). Docs state: "It is not formal verification, so passing tests raise confidence but do not guarantee the absence of bugs"; PBT "provides evidence of correctness, not a proof." Requirements depending on external services or non-determinism "may need mocking, or may be better covered by example-based tests." Languages not stated. (fetched) — [Kiro correctness docs](https://kiro.dev/docs/specs/correctness/)
- Kiro blog (dated 17 Nov 2025, fetched): requirements doc becomes an "executable specification"; universal-condition criteria become property tests; Kiro generates generators and `@given` annotations; framework is Hypothesis via pytest (100 cases per run default); Tyche used to inspect input diversity; each test linked back to its requirement. On failure Kiro "surface[s] this to the developer to make a choice: fix the code, fix the spec, or fix the PBT." Blog admits PBT "can't guarantee your program is absent of bugs, as it's not an exhaustive technique" and that a counterexample may point at a faulty property or spec. The blog text itself did not mention EARS; the docs do. — [Kiro PBT blog](https://kiro.dev/blog/property-based-testing/)
- Kiro GA post gives an EARS example ("THE System SHALL allow authenticated users to view active car listings") — [Kiro GA blog](https://kiro.dev/blog/general-availability/) (from search snippet, not fetched in full)
- Kiro also has a requirements-analysis post ("catching requirement bugs before they become code") — [Kiro blog](https://kiro.dev/blog/deep-spec-analysis/) (title only; not read)
- GitHub Spec Kit README (fetched): has extensions, presets, workflows; `/speckit-converge`, a bug-test step, and checklists/analyze; no mention of property-based testing or formal verification. — [spec-kit](https://github.com/github/spec-kit)
- Search for a Spec Kit extension doing PBT/formal checks found none (absence of evidence from one search only). Related but separate projects: Sedeve-Kit (TLA+-driven test generation for distributed systems, [arXiv 2509.11566](https://arxiv.org/html/2509.11566v1)); Specula (code → TLA+ via Claude Code/Codex/Copilot CLI, [repo](https://github.com/specula-org/specula)).

### Inferences
- A Spec Kit pilot can copy Kiro's pattern with no new tooling: for each EARS requirement with a universal/"shall always" form, add a task that writes a Hypothesis/fast-check property tagged with the requirement ID. Event-driven or one-off requirements stay example tests.
- Kiro's "fix code / fix spec / fix test" triage is the same loop an agent needs in Spec Kit; the risk is the agent "fixing" the property to pass.

### Gaps
- No independent evaluation of Kiro PBT effectiveness found. No data on how many EARS requirements map to properties.
- Not confirmed whether Kiro supports non-Python languages for PBT.

## 2. Lightweight formal methods: PBT, contracts, TLA+/PlusCal, Alloy 6, P, Quint

### Takeaway
PBT is the consensus first step (Wayne: adopt it "and stop there" for most engineers; AWS used it heavily). TLA+/P pay off for distributed/concurrent designs. LLMs write syntactically valid TLA+ but weak or tautological specs unless run through the model checker and reviewed by someone who knows FM.

### Cited Findings
- Hillel Wayne, "LLMs are bad at vibing specifications" (10 Mar 2026, fetched): an AI-written Alloy spec did not compile; assertions were "tautologically true"; AI writes obvious invariants, struggles with concurrency/liveness/action properties; LLMs help experts more than novices. Advice: run model checkers, check each property can fail. — [Computer Things](https://buttondown.com/hillelwayne/archive/llms-are-bad-at-vibing-specifications)
- Wayne, "AI is a gamechanger for TLA+ users" (June 2025, via search summary only): VSCode TLA+ extension lets agents run the SANY parser and retry until spec compiles; proposed fixes after model-check failures were mostly trivial or too coupled to implementation. — [Computer Things](https://buttondown.com/hillelwayne/archive/ai-is-a-gamechanger-for-tla-users)
- Pragmatic Engineer interview (page dated 29 Jul 2026, fetched; takeaways are the newsletter's paraphrase): FM is "a niche tool for most engineers"; "recommends most engineers adopt property-based testing, and stop there"; Amazon's TLA+ found a bug with a 35-step shortest trace missed by reviews and tests; people succeeding with AI-generated specs are often FM experts; "AI bringing formal verification up from maybe 0.1% to 0.3% ... would still be huge." — [Pragmatic Engineer](https://newsletter.pragmaticengineer.com/p/formal-methods-with-hillel-wayne)
- TLA+ Foundation + NVIDIA GenAI-accelerated TLA+ challenge, winners announced Aug 2025; winner Specula (code → TLA+); rules required AI output be checked with TLA+ tools; 3rd place used TLA+ as blueprint for multithreaded Rust code. Second-place attribution (Helwer, constrained decoding) is unconfirmed. — [Foundation challenge](https://foundation.tlapl.us/challenge/), [Aug 2025 update](https://foundation.tlapl.us/blog/2025-08-dev-update)
- NL → TLA+ evaluation (arXiv 2606.05792, 2026): 30 LLMs on 205 specs; "current LLMs do not generate reliable TLA+ specifications without expert oversight"; five hallucination categories. SysMoBench (arXiv 2509.23130, 2025): LLMs good at TLA+ syntax, weak at conformance to the real system and invariants. TLA-Prover (fine-tuned gpt-oss-20b) 9/30 at top tier vs 8.6% baseline. Summaries from search; not fetched. — [arXiv 2606.05792](https://arxiv.org/pdf/2606.05792), [TLA-Prover](https://arxiv.org/pdf/2606.06133)
- AWS, "Systems correctness practices at Amazon Web Services" (Brooker & Desai, CACM/ACM Queue 2025): spans TLA+, P (developed at AWS since 2019; PObserve for validating systems in test and production), property-based testing in S3 ShardStore, fuzzing, runtime monitoring; notes TLA+ was harder to pick up as adoption spread beyond early teams. Direct fetch failed (HTTP 403); content is from search summary only. — [CACM](https://cacm.acm.org/practice/systems-correctness-practices-at-amazon-web-services), [ACM Queue](https://queue.acm.org/detail.cfm?id=3712057)
- PBT with LLMs: an agent (Claude Opus 4.1) inferring properties from Python code/docs and writing Hypothesis tests reported finding diverse bugs with few false alarms (arXiv 2510.09907; from search snippet). ChekProp (CPS, arXiv 2505.23549): 47% of generated PBTs executable with minor edits. A study using PBT to check LLM code found unit-test benchmarks may overestimate correctness (Bose, Virginia Tech). PBT-Bench (NeurIPS 2026 poster). — [2510.09907](https://arxiv.org/pdf/2510.09907v1), [2505.23549](https://arxiv.org/html/2505.23549v2), [PBT-Bench](https://neurips.cc/virtual/2026/poster/138920)

### Inferences
- Recommended order of cost: contracts/assertions + PBT → TLA+/P only for a component with concurrency/distributed state → proof-based tools.
- For an LLM-written TLA+/Alloy spec, mandatory guardrails: model checker must pass, each invariant must have a demonstrated failing mutant, human reviews invariants.

### Gaps
- Nothing retrieved on Quint (Informal Systems), Alloy 6 features, or design-by-contract tooling (e.g., Python icontract, Eiffel, Rust/Kani contracts) beyond the above. Not searched specifically.
- TLA+ Foundation 2025 LLM work beyond the challenge not explored.
- Could not read the CACM article directly; ShardStore numbers not obtained.

## 3. Verification-aware languages with LLMs (Dafny, Verus, Lean, F*, Kani)

### Takeaway
Success is high on small single-function benchmarks (Dafny 80–96%) and collapses on compositional or system-level tasks (7–28% Dafny; ~20% Verus with older tooling, >80% with newer agents on one benchmark). Fine for research and narrow components; not a pilot-sized default.

### Cited Findings
- Vericoding benchmark (arXiv 2509.22908, Sep 2025, fetched): 12,504 formal specs (3,029 Dafny, 2,334 Verus, 7,141 Lean); off-the-shelf LLMs: Lean 27%, Verus 44%, Dafny 82%; NL descriptions didn't help significantly; Dafny pure-verification rose 68% → 96% in a year. — [arXiv](https://arxiv.org/abs/2509.22908)
- DafnyBench (2024): best 68%. DafnyComp ("Local success does not compose", arXiv 2509.23061, Sep 2025): best ~7% on compositional specs despite high syntax correctness. AxDafny (agentic): 28.0% of hard LCB-Pro-Dafny instances. All from search summary. — [DafnyBench](https://arxiv.org/html/2406.08467v1), [DafnyComp](https://arxiv.org/html/2509.23061v1)
- "Dafny as Verification-Aware Intermediate Language for Code Generation" (arXiv 2501.06283, Jan 2025; Li, Zetzsche, Somayyajula; Zetzsche at Amazon): prototype with Claude Sonnet 3.5; LLM writes Dafny + proof, verifier accepts/rejects, verified code compiled to Python; evaluated on HumanEval. Amazon Automated Reasoning supports Dafny and has used it for AWS authorization logic. miniF2F-Dafny (Dec 2025): Dafny automation alone solves 39–44%. This is an Amazon-affiliated research prototype, not a product claim. — [arXiv](https://arxiv.org/abs/2501.06283)
- AutoVerus (Verus): >90% on its own 150-task set (authors' benchmark); on VeruSAGE-Bench (849 tasks from 8 Verus systems; arXiv 2512.18436, Dec 2025) AutoVerus ~20%; best newer agent setups >80%; Sonnet 4.5 81% normal / 57% no-lemma tasks; HumanEval-Verus 92% / 74%. Benchmarks not comparable. — [AutoVerus](https://arxiv.org/pdf/2409.13082), [VeruSAGE](https://arxiv.org/pdf/2512.18436)
- Kani (AWS Rust model checker): proof harnesses run per code change in Firecracker and s2n-quic; Rust std-lib verification campaign runs >16,000 harnesses per change (2026 paper; auto harness generation skipped 17,207 generic functions). — [AWS OSS blog](https://aws.amazon.com/blogs/opensource/how-open-source-projects-are-using-kani-to-write-better-software-in-rust), [arXiv 2606.17374](https://arxiv.org/pdf/2606.17374). HarnessLLM (arXiv 2607.22161) targets LLM-generated Kani harnesses; results not read.
- JetBrains Research (Mar 2025) found promising Claude 3.5 Sonnet results for Dafny/Nagini/Verus (cited second-hand via Willison). — [Willison](https://simonwillison.net/2025/Dec/9/formal-verification/)

### Inferences
- Benchmark numbers are mostly vendor/academic self-benchmarks on small functions; none show an agent delivering a verified feature in a mixed-skill team.
- Kani is the lowest-friction verified-style option for Rust teams (bounded model checking, no proofs); Dafny is the most LLM-tractable.

### Gaps
- Lean 4 for programs and F*: only the Lean figure (27%) found. No Claude/agent real-world case reports of verified production code found. Version/model dates for benchmarks not checked.
- Two Vericoding sources disagreed on framing (82% off-the-shelf vs 68→96% trend); both appear in the same paper, different measures.

## 4. Industry economics, opinions, critiques

### Takeaway
Proof-level verification historically costs orders of magnitude more than the code (seL4); Kleppmann predicts AI collapses that cost, while Wayne expects only a modest rise. Both agree the spec-correctness problem remains and expertise is the bottleneck.

### Cited Findings
- Kleppmann, "Prediction: AI will make formal verification go mainstream" (8 Dec 2025, fetched): seL4 took "23 lines of proof and half a person-day for every single line of implementation" (8,700 lines C, ~200,000 lines Isabelle); LLMs improving at proof scripts; proof checker rejects invalid proofs so errors are self-correcting; verified code is only as good as its spec; NL↔formal translation may lose subtleties ("manageable risk"); limiting factor is culture; bugs are a negative externality; "a few hundred people in the world" can write such proofs. This is a prediction, not evidence. — [Kleppmann](https://martin.kleppmann.com/2025/12/08/ai-formal-verification.html)
- Counterviews: HN commenters note FM doesn't address unclear UIs, changing APIs; type systems are already mainstream FM (via search summary of [HN thread](https://news.ycombinator.com/item?id=46294574)). Wayne (above): FM niche; ordinary checks are "right in 99%+ of cases"; real-world specs are hard (e.g., "file with most lines" has encoding/symlink edge cases).
- AWS 2015 CACM and 2025 CACM trajectory: TLA+ found deep bugs; adoption widened to P, PBT, runtime monitoring. A survey "Software is infrastructure" (arXiv 2506.13821) discusses failure costs and the case for FM (title only; not read). — [arXiv](https://arxiv.org/pdf/2506.13821)
- Meta ACH (FSE Companion '25, deployed 28 Oct–31 Dec 2024): mutation-guided LLM test generation; 10,795 Kotlin classes, 9,095 mutants, 571 tests; engineers accepted 73%, 36% privacy-relevant; 277 (49%) tests would have been dropped by a coverage-only criterion; equivalent-mutant detector precision 0.79/recall 0.47 (0.95/0.96 with preprocessing). Vendor-internal study, but peer-reviewed. — [arXiv](https://arxiv.org/html/2501.12862v1), [Meta blog](https://engineering.fb.com/2025/02/05/security/revolutionizing-software-testing-llm-powered-bug-catchers-meta-ach/)

### Inferences
- "Verified the wrong thing" risk maps directly to the EARS/spec layer: the property or formal spec is derived from the same requirements an LLM may have misread. Mutation testing of the property suite is a cheap independent check on property strength.

### Gaps
- No primary-source numbers for CompCert, s2n, Microsoft, or seL4 beyond Kleppmann's secondhand figure; no independent cost/benefit study of FM in small teams found. Zelkova not covered.

## 5. Where FM pays off vs not

### Takeaway
Pays off: concurrency, distributed protocols, security/authorization policies, state machines, safety-critical, stable well-bounded components. Does not: UI, CRUD, fast-changing requirements, fuzzy specs.

### Cited Findings
- Pay-off examples: TLA+ at Amazon (35-step trace bug), rail-transponder firmware, AWS authorization logic in Dafny, Kani on Firecracker/s2n-quic, ShardStore PBT. Sources as above (Pragmatic Engineer, arXiv 2501.06283, AWS OSS blog, CACM summary).
- Kiro docs: PBT poorly fits requirements depending on external services/non-determinism. Wayne: spec difficulty, niche. HN: FM doesn't help unclear UIs and changing APIs.

### Inferences
- Pilot-sized next step for Spec Kit + EARS (my synthesis, not a sourced claim): (1) add a PBT task per universal EARS requirement with requirement-ID traceability; (2) run mutation testing (e.g., mutmut/Stryker) on the property suite as a gate; (3) optionally one TLA+/P model for the single most concurrent/stateful component, checked by TLC and human-reviewed. Defer Dafny/Verus/Lean.

### Gaps
- No sourced numbers on FM ROI in UI/CRUD; the "does not pay off" side rests on opinion pieces.
