# AGENTS.md

Shared instructions for AI coding agents working in this repository.

## Workflow

This project uses [Spec Kit](https://github.com/github/spec-kit) (spec-driven development).

- Project principles live in `.specify/memory/constitution.md`; follow them.
- Feature specs, plans, and tasks live under `specs/<NNN-feature-name>/`.
- Typical flow: constitution → specify → (clarify) → plan → tasks → (analyze) → implement.

## Git

- Default branch: `main`.
- Each feature is developed on its own numbered branch (e.g. `001-feature-name`), created by Spec Kit's git extension.
- Branching and auto-commit settings: `.specify/extensions/git/git-config.yml`.
