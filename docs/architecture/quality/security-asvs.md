---
type: Quality Scenario
title: Security level and headers
description: The system meets the OWASP ASVS level, limits the request body size, and sets the security headers that the Standards name.
tags: ["10", security]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: constitution-standards
    resource: ../../../.specify/memory/constitution.md#technology-stack--engineering-standards
    title: Constitution, Standards (Security)
  - id: research-001
    resource: ../../../specs/001-tasklists-tracer/research.md
    title: Spec 001, research R9
  - id: app-rs
    resource: ../../../crates/api/src/app.rs
    title: crates/api/src/app.rs
  - id: tasks-001
    resource: ../../../specs/001-tasklists-tracer/tasks.md
    title: Spec 001, tasks (open task T142)
---

# Security level and headers

Stimulus: a client sends a request to the API. Measure: the ASVS level, the body limit, and the
headers that the [Standards](../../../.specify/memory/constitution.md#technology-stack--engineering-standards) set.[^constitution-standards]
This scenario is part of the [quality requirements](../sections/10-quality-requirements.md).

# Check

The middleware order in [`app.rs`](../../../crates/api/src/app.rs) places the security headers
outermost and the body limit inside them.[^app-rs] Research R9 records the header decisions.[^research-001]
No source in the repository describes one check that measures the ASVS level as a whole. Open task
T142 is an ASVS gap ([risk](../risks/tls-termination-open.md)).[^tasks-001]

# Measured on

- Building block: [api](../building-blocks/api.md).
- Decisions: [001 R9, UI architecture](../decisions/001-r9.md).

[^constitution-standards]: Constitution, Standards (Security)

[^research-001]: Spec 001, research R9

[^app-rs]: crates/api/src/app.rs

[^tasks-001]: Spec 001, tasks (open task T142)
