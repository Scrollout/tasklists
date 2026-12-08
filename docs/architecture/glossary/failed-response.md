---
type: Glossary Term
title: Failed Response
description: "What a save gets back when it fails: a status, a body, or no response."
tags: [glossary]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:50Z" }
sources:
  - id: spec-003
    resource: ../../../specs/003-ui-property-tests/spec.md#key-entities
    title: Spec 003, Key Entities
---

# Failed Response

A failed response is what a save gets back when it fails.[^spec-003] It is an HTTP status, a body, or no response at all.[^spec-003] The body is a problem description, other data, or nothing.[^spec-003]

Definition: [Spec 003, Key Entities](../../../specs/003-ui-property-tests/spec.md#key-entities). The [glossary section](../sections/12-glossary.md) lists the term.

# Related

Feature: [003 UI property tests](../features/003-ui-property-tests.md). Code: [`problem`](../building-blocks/api/problem.md), [`problem_types`](../building-blocks/api/problem_types.md). Building block: [ui](../building-blocks/ui.md).

[^spec-003]: Spec 003, Key Entities
