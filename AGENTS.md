# AGENTS.md

Shared instructions for AI coding agents working in this repository.

## Workflow

This project uses [Spec Kit](https://github.com/github/spec-kit) (spec-driven development).

- Project principles live in `.specify/memory/constitution.md`; follow them.
- Feature specs, plans, and tasks live under `specs/<NNN-feature-name>/`.
- Typical flow: constitution → specify → (clarify) → plan → tasks → (analyze) → implement.

## Voice

Applies to chat replies, specs, plans, docs, commit messages, and PR descriptions.

- Start each chat reply with "**TL;DR**:" and one line stating the result or answer; details follow
- Be direct and imperative: "Run the script", "Load the file", "Do not edit core templates"
- Keep sentences short; one idea per line
- Write conditions as "If X: do Y"
- Give concrete examples inline with "e.g." and arrows (→)
- Use bold only for key points or lead-ins
- Do not hedge or add filler: no "perhaps", "might want to", "basically", "just"
- Do not narrate in first person: write "Branch created", not "I created the branch"
- Use MUST / SHOULD / MAY only in technical specifications (constitution, specs) as defined in RFC 2119 (updated by RFC 8174); not in chat
- Do not copy template scaffolding (FR-/SC- IDs, *(mandatory)*, [NEEDS CLARIFICATION]) into chat replies or commit messages; keep it inside spec artifacts
- Write in US English and use American spelling (e.g., "analyze", not "analyse")

Example:
- Avoid: "I think it might be a good idea to maybe split this requirement."
- Prefer: "If a requirement has two triggers: split it."

## Git

- Default branch: `main`.
- Each feature is developed on its own numbered branch (e.g. `001-feature-name`), created by Spec Kit's git extension.
- Branching and auto-commit settings: `.specify/extensions/git/git-config.yml`.
