---
type: Cross-cutting Concept
title: UI Text
description: UI text lives in a message catalog, and a pseudo-locale run finds untranslated text.
tags: ["08"]
generated: { by: "claude-code/claude-sonnet-5-5", at: "2026-12-08T10:58:53Z" }
sources:
  - id: constitution-ix
    resource: ../../../.specify/memory/constitution.md#ix-single-source-of-truth
    title: Constitution, Principle IX
  - id: messages
    resource: ../../../ui/messages/en.json
    title: ui/messages/en.json
  - id: locale
    resource: ../../../ui/src/lib/locale.ts
    title: ui/src/lib/locale.ts
---

# UI Text

Labels, messages, and errors of the UI live in a message catalog. Literal user-facing strings in components are forbidden.[^constitution-ix] The catalog is `ui/messages/en.json`.[^messages] The rule is part of the [cross-cutting concepts](../sections/08-cross-cutting-concepts.md) and follows [Principle IX](../principles/ix-single-source-of-truth.md).

An E2E run in a pseudo-locale fails on any untranslated text.[^constitution-ix] The UI selects the locale from a query parameter.[^locale] See [ui](../building-blocks/ui.md) and [stack decision ui-text](../decisions/stack-ui-text.md).

[^constitution-ix]: Constitution, Principle IX

[^messages]: ui/messages/en.json

[^locale]: ui/src/lib/locale.ts
