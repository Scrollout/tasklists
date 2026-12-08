# Constitution Principle

* [I. Tracer-First Delivery](i-tracer-first-delivery.md) - Delivery starts with one thin end-to-end slice that later features extend.
* [II. Traceable Requirements](ii-traceable-requirements.md) - Requirements, edge cases, and tests trace to each other.
* [III. Test-First](iii-test-first.md) - Tests come first, each layer has its own test level, and tests are deterministic.
* [IV. Layered Architecture](iv-layered-architecture.md) - Five layers with inward dependencies, enforced at compile time.
* [IX. Single Source of Truth](ix-single-source-of-truth.md) - One source per value, enforced by tooling.
* [V. Formally Verified Domain](v-formally-verified-domain.md) - TLA+ models check domain state and concurrency in the design.
* [VI. Contract-First API](vi-contract-first-api.md) - The OpenAPI document is written first and is the source of truth for the API.
* [VII. Resource Efficiency](vii-resource-efficiency.md) - Measured budgets and regression gates keep the system lean.
* [VIII. Container-Native Operations](viii-container-native-operations.md) - Every component runs as a minimal, locked-down container.
* [X. Build-Time Compilation](x-build-time-compilation.md) - All compilation and code generation happen during the image build, and generated code is not committed.
* [XI. Proved Domain Code](xi-proved-domain-code.md) - Rules in domain code carry Verus proofs, and unproved facts sit on a trusted list.
