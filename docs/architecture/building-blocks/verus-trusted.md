---
type: Building Block
title: verus-trusted
description: Standard-library facts that the Verus proofs trust without proof, not linked into the product.
tags: ["05"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: manifest
    resource: ../../../crates/verus-trusted/Cargo.toml
    title: Manifest of the verus-trusted crate
  - id: check-layers
    resource: ../../../scripts/check-layers.sh
    title: Layer check script
---

# verus-trusted

`verus-trusted` holds standard-library facts that the proofs trust without proof.[^manifest] It is not linked into the product.[^manifest] Its only dependency is the optional `vstd` crate, pulled in by the `verus` feature.[^manifest] The block belongs to the [building block view](../sections/05-building-block-view.md). [Principle XI](../principles/xi-proved-domain-code.md) governs proof code.[^manifest]

# Dependencies

- Depends on no workspace crate.[^manifest]
- Only [domain](domain.md) may depend on it, and only optionally.[^check-layers]

[^manifest]: Manifest of the verus-trusted crate

[^check-layers]: Layer check script
