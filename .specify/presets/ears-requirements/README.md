# EARS Requirements

A [Spec Kit](https://github.com/github/spec-kit) preset that writes the functional requirements of
`spec.md` in the EARS patterns: Ubiquitous, Event-driven, State-driven, Unwanted behavior, Optional
feature, Complex.

## Templates Included

| Template        | Type     | Strategy                                              | Description                                                                                    |
| --------------- | -------- | ----------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| `spec-template` | template | `replace-section`, selector `functional-requirements` | Replaces the body of `### Functional Requirements`; the rest of the stock template stays as is |

The body (`templates/functional-requirements.md`) holds the EARS comment, one example per pattern
(FR-001 to FR-006), and the stock `[NEEDS CLARIFICATION]` examples with `SHALL` (FR-007, FR-008).

## Install

From a release:

```bash
specify preset add --from https://github.com/Scrollout/spec-kit-presets/releases/download/ears-requirements-v1.0.2/ears-requirements.zip
```

## Development

1. Edit `templates/functional-requirements.md`
2. Install a fresh copy from a local clone (`--dev` copies, it does not link):
   `specify preset remove ears-requirements && specify preset add --dev <clone>/ears-requirements`
3. Verify resolution: `specify preset resolve spec-template`
4. Check the composed template:
   `.specify/scripts/bash/resolve-template.sh spec-template --json | jq -r .TEMPLATE_CONTENT`

A project override `.specify/templates/overrides/spec-template.md` wins over this preset; do not add
one.

## Requirements

- Spec Kit 1.4.7 or later (verified with 1.4.7)
- Python 3 and PyYAML for the shell template resolution

## License

MIT, see [LICENSE](LICENSE).
