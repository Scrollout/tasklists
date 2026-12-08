---
type: Deployment Node
title: Compose service tlc
description: The `tlc` service runs the TLA+ model checker in a hardened Java container in the `tlc` profile.
tags: ["07"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T11:01:22Z" }
sources:
  - id: compose
    resource: ../../../compose.yaml
    title: Compose file
  - id: ci-agents
    resource: ../../../AGENTS.md
    title: AGENTS.md, CI section
---

# Compose service tlc

The `tlc` service runs the TLA+ model checker for the models in `formal/`.[^compose] It is part of the [deployment view](../sections/07-deployment-view.md). CI gate 4 runs the models through the same `just` recipe.[^ci-agents]

# Runtime properties

- Profile `tlc` starts it.[^compose]
- It runs hardened, non-root, with CPU and memory limits.[^compose]
- It reads the model checker jar from a cache directory and writes error traces to `target/tlc`.[^compose]
- No source in the repository describes a runtime link between `tlc` and the product building blocks. The service checks design models only.

[^compose]: Compose file

[^ci-agents]: AGENTS.md, CI section
