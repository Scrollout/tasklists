#!/usr/bin/env bash
# Decides which CI gates run (the `Decide` step of the `changes` job in .github/workflows/ci.yml).
# Kept in one script so the copy CI runs is the copy ui/tests/repo/ci-paths.test.ts tests.
# Inputs (environment): EVENT (github.event_name), CI_CHANGED, CODE_CHANGED, PROOFS_CHANGED
#   ("true" | "false": results of the filters in .github/ci-paths.yml).
# Outputs: `heavy`, `proofs`, and `reason` as key=value lines on stdout, and appended to
#   $GITHUB_OUTPUT when it is set.
set -euo pipefail

event=${EVENT:?EVENT is not set}
ci_changed=${CI_CHANGED:-false}
code_changed=${CODE_CHANGED:-false}
proofs_changed=${PROOFS_CHANGED:-false}

heavy=false
proofs=false
if [[ "$event" != "pull_request" ]]; then
    heavy=true proofs=true reason="push to main: every gate runs"
elif [[ "$ci_changed" == "true" ]]; then
    heavy=true proofs=true reason="CI configuration or justfile changed: every gate runs"
elif [[ "$code_changed" == "true" ]]; then
    heavy=true reason="code changed: gates 2-9 run"
    [[ "$proofs_changed" == "true" ]] && proofs=true reason="code changed: gates 2-10 run"
else
    reason="documentation and specification changes only: gates 2-10 skipped"
fi

emit() {
    echo "$1"
    [[ -z "${GITHUB_OUTPUT:-}" ]] || echo "$1" >> "$GITHUB_OUTPUT"
}
echo "$reason"
emit "heavy=$heavy"
emit "proofs=$proofs"
emit "reason=$reason"
