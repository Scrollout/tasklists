#!/usr/bin/env bash
# UI check command for the planted-bug runner (spec 003 FR-014; contracts/ui-planted-bugs.md).
# `scripts/check-planted-bugs.sh` runs it as PROOF_CMD inside a temporary worktree that holds one
# planted patch. It runs one Vitest file there and reports whether that file caught the bug.
#
# Usage: ui-planted-check.sh <test file under ui/tests/> [<module, ignored>]
# Exit:  1  bug caught: at least one test failed (an assertion, or an error inside a test)
#        0  bug missed: every test passed
#        2  the check could not run: no test file, no test ran, a file failed to load, or setup failed
# On exit 1 the first output line names the first failing test; the runner prints it as the reason.
set -uo pipefail

test_file=${1:-}
if [[ -z "$test_file" ]]; then
    echo "usage: ui-planted-check.sh <test file under ui/tests/> [<module>]"
    exit 2
fi

worktree=$(git rev-parse --show-toplevel) || exit 2
common=$(git rev-parse --path-format=absolute --git-common-dir) || exit 2
main=$(dirname "$common")
ui=$worktree/ui

# A linked worktree has no node_modules and no generated code (both are gitignored): copy them from
# the main worktree (research R9). A symlinked node_modules does not work: Vite resolves it to the
# main worktree, outside the worktree root, and refuses to load
# `@testing-library/svelte/src/vitest.js` from there. The copy is made once per worktree.
if [[ "$worktree" != "$main" ]]; then
    if [[ ! -e "$ui/node_modules" ]]; then
        cp -a --reflink=auto "$main/ui/node_modules" "$ui/node_modules" || exit 2
    fi
    for dir in src/lib/generated src/lib/paraglide; do
        if [[ ! -d "$main/ui/$dir" ]]; then
            echo "missing $main/ui/$dir: run 'just generate' first"
            exit 2
        fi
        rm -rf "${ui:?}/$dir"
        cp -a "$main/ui/$dir" "$ui/$dir" || exit 2
    done
fi

if [[ ! -f "$ui/tests/$test_file" ]]; then
    echo "no test file ui/tests/$test_file"
    exit 2
fi

result=$(mktemp)
trap 'rm -f "$result"' EXIT
# UI_PLANTED_CHECK=1: a property may skip shrinking here, since only the failure counts (UP-12).
(cd "$ui" && UI_PLANTED_CHECK=1 npx vitest run "tests/$test_file" --reporter=json --outputFile="$result") > /dev/null 2>&1

# Read the Vitest JSON report: exit 1, 0, or 2 as above.
node --input-type=module - "$result" <<'EOF'
import { readFileSync } from 'node:fs';
let report;
try {
  report = JSON.parse(readFileSync(process.argv[2], 'utf8'));
} catch {
  console.log('no Vitest report: the test file did not run');
  process.exit(2);
}
const files = report.testResults ?? [];
const unloaded = files.find((file) => file.status === 'failed' && file.assertionResults.length === 0);
if (unloaded) {
  console.log(`test file failed to load: ${(unloaded.message ?? '').split('\n')[0]}`);
  process.exit(2);
}
if (!report.numTotalTests) {
  console.log('no test ran');
  process.exit(2);
}
const failed = files.flatMap((file) => file.assertionResults).find((test) => test.status === 'failed');
if (failed) {
  console.log(`${failed.fullName} failed`);
  process.exit(1);
}
process.exit(0);
EOF
