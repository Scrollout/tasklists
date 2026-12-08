---
type: Feature
title: "005 Verus pilot"
description: The feature proves the static-file path rules of the API with Verus.
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:59:39Z" }
sources:
  - id: spec
    resource: ../../../specs/005-verus-pilot/spec.md
    title: Specification of feature 005-verus-pilot
---

# 005 Verus pilot

This pilot proves two pure functions of the static-file path check in the `api` crate with Verus. It reuses the Verus setup of the domain crate and keeps product behavior unchanged.[^spec] The specification is [specs/005-verus-pilot/spec.md](../../../specs/005-verus-pilot/spec.md).

# Motivation

The spec names [Principle XI](../principles/xi-proved-domain-code.md) as its basis.[^spec]

[^spec]: Specification of feature 005-verus-pilot
