#!/usr/bin/env bash
# Documentation check command for the planted-bug runner (spec 006 FR-019; contracts/docs-check.md).
# `scripts/check-planted-bugs.sh` runs it as PROOF_CMD inside a worktree that holds one planted
# patch of the architecture bundle. It runs the steps of `just docs-check` one by one.
#
# Usage: docs-planted-check.sh [<ignored>...]   (the patch header names the fault, not a function)
# Exit:  1  fault caught: the validator reported a finding, or a Vitest test failed
#        0  fault missed: every step passed
#        2  the check could not run: validator exit 2, Docker or fetch failure, Vitest load error
# The first output line gives the reason; the runner prints it.
set -uo pipefail

worktree=$(git rev-parse --show-toplevel) || exit 2
common=$(git rev-parse --path-format=absolute --git-common-dir) || exit 2
main=$(dirname "$common")
cd "$worktree" || exit 2

# A linked worktree has no node_modules and no OKF cache (both are gitignored): copy them from the
# main worktree once, as scripts/ui-planted-check.sh does. A symlink does not work: Vite resolves
# node_modules outside the worktree root, and the container mounts only the worktree.
if [[ "$worktree" != "$main" ]]; then
    if [[ ! -e ui/node_modules ]]; then
        cp -a --reflink=auto "$main/ui/node_modules" ui/node_modules || exit 2
    fi
    if [[ -d "$main/.cache/okf" && ! -e .cache/okf ]]; then
        mkdir -p .cache && cp -a --reflink=auto "$main/.cache/okf" .cache/okf || exit 2
    fi
fi

rm -rf target/docs-check
mkdir -p target/docs-check
log=target/docs-check/planted.log

# 1. OKF validator: exit 1 = findings (caught), any other non-zero = could not run.
status=0
just docs-validate > "$log" 2>&1 || status=$?
if [[ $status -eq 1 ]]; then
    finding=$(grep -m 1 -E ': (error|warning|info) [A-Z][0-9]+ ' target/docs-check/validate.txt)
    echo "validate.py: ${finding:-finding}"
    exit 1
fi
if [[ $status -ne 0 ]]; then
    last=$(tail -n 1 "$log")
    echo "validate.py could not run (exit $status): $last"
    exit 2
fi

# 2. Graph view: any failure (fetch, commit check, Docker) = could not run.
if ! just docs-graph >> "$log" 2>&1; then
    last=$(tail -n 1 "$log")
    echo "docs-graph could not run: $last"
    exit 2
fi

# 3. Vitest: failed tests > 0 = caught; a failed run with no failed test = could not run.
report=target/docs-check/vitest.json
(cd ui && npx vitest run --config vitest.docs.config.ts --reporter=json \
    --outputFile="../$report") >> "$log" 2>&1
node --input-type=module - "$report" <<'EOF'
import { readFileSync } from 'node:fs';
let report;
try {
  report = JSON.parse(readFileSync(process.argv[2], 'utf8'));
} catch {
  console.log('no Vitest report: the documentation tests did not run');
  process.exit(2);
}
const files = report.testResults ?? [];
const failed = files.flatMap((file) => file.assertionResults).find((test) => test.status === 'failed');
if (failed) {
  console.log(`${failed.fullName} failed`);
  process.exit(1);
}
if (files.some((file) => file.status === 'failed') || !report.numTotalTests) {
  console.log('the documentation tests failed to load');
  process.exit(2);
}
process.exit(0);
EOF
