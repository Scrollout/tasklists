#!/usr/bin/env bash
# Principle III: the mutation score of a cargo-mutants run must reach a minimum.
#   Usage: check-mutation-score.sh <mutants.out/outcomes.json> <minimum percent>
# Score = caught / (caught + missed + timeout); a timeout counts as not caught, so it never
# raises the score. Unviable mutants (they do not compile) are left out.
set -euo pipefail

outcomes="$1"
minimum="$2"

counts=$(jq -r '"\(.caught) \(.missed) \(.timeout)"' "$outcomes")
read -r caught missed timeout <<<"$counts"
viable=$((caught + missed + timeout))
if [[ "$viable" -eq 0 ]]; then
    echo "mutation score: no viable mutants in $outcomes" >&2
    exit 1
fi
score=$((100 * caught / viable))
echo "mutation score: ${score}% (${caught} caught, ${missed} missed, ${timeout} timed out; minimum ${minimum}%)"
if [[ "$score" -lt "$minimum" ]]; then
    echo "missed mutants:" >&2
    cat "$(dirname "$outcomes")/missed.txt" "$(dirname "$outcomes")/timeout.txt" >&2
    exit 1
fi
