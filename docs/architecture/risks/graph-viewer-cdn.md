---
type: Risk
title: Graph viewer loads CDN scripts without integrity
description: The graph viewer page loads two scripts from a CDN without integrity attributes, and research R7 records the risk.
tags: ["11"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:46Z" }
sources:
  - id: research-006
    resource: ../../../specs/006-arc42-okf-docs/research.md
    title: Spec 006, research R7
---

# Graph viewer loads CDN scripts without integrity

The page that the OKF viewer writes loads two scripts from `cdn.jsdelivr.net` without `integrity`
attributes.[^research-006] Research R7 records the risk as a Risk concept.[^research-006] This risk is
part of the [risks and technical debts](../sections/11-risks-and-technical-debts.md).

# Effect

A reader needs network access and trusts that CDN.[^research-006] The page is generated and not
committed.[^research-006]

# Concerns

- Decision: [006 R7, graph view](../decisions/006-r7.md).
- Feature: [006, arc42 documentation as an OKF bundle](../features/006-arc42-okf-docs.md).

[^research-006]: Spec 006, research R7
