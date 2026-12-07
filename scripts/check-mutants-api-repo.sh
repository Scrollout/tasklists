#!/usr/bin/env bash
# Spec 004 SC-002 and SC-004 (quickstart Q3): joins the shards of `just mutants-api-repo`.
#   Usage: check-mutants-api-repo.sh <results dir> <shard count>
# The results dir holds <k>/mutants.out/ for each shard k. Fails if:
#   - a shard is missing or did not finish;
#   - a test container did not start in any run (SC-002: no container-engine failure);
#   - no mutant of the targeted files ran, or one was missed or timed out (SC-004).
# Missed mutants in other files are listed; they do not fail the check.
set -euo pipefail

dir="$1"
shards="$2"
targets='^crates/(api/src/dto\.rs|api/src/static_files\.rs|repository/src/sweeper\.rs):'
start_failed='the test container did not start'

failed=0
caught=0
missed=0
timeout=0
unviable=0
for ((k = 0; k < shards; k++)); do
    out="$dir/$k/mutants.out"
    end_time=null
    if [[ -f "$out/outcomes.json" ]]; then
        end_time=$(jq -r '.end_time' "$out/outcomes.json")
    fi
    if [[ "$end_time" == null ]]; then
        echo "shard $k of $shards: no finished run in $out" >&2
        failed=1
        continue
    fi
    counts=$(jq -r '"\(.caught) \(.missed) \(.timeout) \(.unviable)"' "$out/outcomes.json")
    read -r c m t u <<<"$counts"
    caught=$((caught + c))
    missed=$((missed + m))
    timeout=$((timeout + t))
    unviable=$((unviable + u))
done
echo "mutants: ${caught} caught, ${missed} missed, ${timeout} timed out, ${unviable} unviable"

shopt -s nullglob
logs=("$dir"/*/mutants.out/log/*.log)
caught_files=("$dir"/*/mutants.out/caught.txt)
missed_files=("$dir"/*/mutants.out/missed.txt "$dir"/*/mutants.out/timeout.txt)

if [[ ${#logs[@]} -gt 0 ]] && grep -lF "$start_failed" "${logs[@]}" >/dev/null; then
    echo "SC-002: $start_failed in:" >&2
    grep -lF "$start_failed" "${logs[@]}" >&2
    failed=1
fi

targeted_caught=$(cat "${caught_files[@]}" /dev/null | grep -cE "$targets" || true)
targeted_failed=$(cat "${missed_files[@]}" /dev/null | grep -E "$targets" || true)
if [[ "$targeted_caught" -eq 0 && -z "$targeted_failed" ]]; then
    echo "SC-004: no mutant of the targeted files ran" >&2
    failed=1
fi
if [[ -n "$targeted_failed" ]]; then
    echo "SC-004: targeted mutants missed or timed out:" >&2
    echo "$targeted_failed" >&2
    failed=1
fi
echo "targeted files: ${targeted_caught} caught"

other=$(cat "${missed_files[@]}" /dev/null | grep -vE "$targets" || true)
if [[ -n "$other" ]]; then
    echo "missed or timed out in other files (not checked by SC-004):"
    echo "$other"
fi
exit "$failed"
