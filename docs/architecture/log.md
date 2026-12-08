# Bundle history

## 2026-12-08

* **Update**: Corrected [no performance regression](quality/performance-regression.md) and [image size](quality/image-size.md): the `perf` gate compares only the metrics of the `just perf` summary, not the image size. Added the risk [image size not compared with main](risks/image-size-not-compared.md) and listed it in [section 11](sections/11-risks-and-technical-debts.md) (quickstart Q6, task T049).
* **Update**: Added the element, principle, and feature concepts of User Story 2 (tasks T035–T047): [principles](principles/index.md), [features](features/index.md), [building blocks](building-blocks/index.md) at level 1 and level 2, [runtime](runtime/index.md), [deployment](deployment/index.md), [cross-cutting](cross-cutting/index.md), [decisions](decisions/index.md), [quality](quality/index.md), [risks](risks/index.md), and [glossary](glossary/index.md). Each section now links each concept it holds; the root [index](index.md) lists each directory (task T048).
* **Update**: Changed the bundle to the form of the official OKF implementation (`src/reference_agent/bundle/index.py`, `bundles/*`, SPEC §4.2, §8, §9): the root [index](index.md) lists only `# Subdirectories`; the arc42 credit is the root frontmatter key `x-tasklists-structure`; the [sections index](sections/index.md) groups the sections under their type and sorts them by title; section titles carry the arc42 number; section bodies use top-level `#` headings.
* **Update**: Corrected claims in sections 01, 03, 04, 05, 06, 08, 09, 10, 11, and 12 against their sources, and replaced copied values with links (tasks T066–T073).
* **Initialization**: Created the bundle root [index](index.md) and the 12 arc42 [sections](sections/index.md) (feature 006, User Story 1).
