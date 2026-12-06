#!/usr/bin/env bash
# Principle VII: fail on a regression of more than 10% against the `main` baseline, even within
# budget. Both files hold {"metrics": {"<name>": {"value": <number>, "better": "lower"|"higher"}}}
# as written by `just perf` (target/perf/summary.json). On pull requests `just perf` measures main's
# image on the same runner first (target/perf-baseline/summary.json); if that image cannot be
# pulled, CI downloads the stored `perf-budgets` artifact of a `main` run to the same path.
#   Usage: compare-budgets.sh <current summary.json> <baseline summary.json> [max regression %]
# No baseline file (e.g. the first run on main): nothing to compare, exit 0 with a notice.
# Latency noise floor (constitution VII, v3.5.0): a metric in milliseconds (name ends in `_ms`)
# that changes by less than 1 ms is reported as `noise` and never fails, whatever its percentage.
set -euo pipefail

current="$1"
baseline="$2"
max_regression_percent="${3:-10}"

if [[ ! -f "$baseline" ]]; then
    echo "budget comparison: no baseline at $baseline; skipped" >&2
    exit 0
fi

report=$(jq -n -r --slurpfile cur "$current" --slurpfile base "$baseline" --argjson max "$max_regression_percent" '
  ($cur[0].metrics) as $c | ($base[0].metrics) as $b
  | [ $c | to_entries[]
      | select(.value.value != null and ($b[.key].value // null) != null and $b[.key].value != 0)
      | .key as $k | .value.value as $now | $b[$k].value as $was | .value.better as $better
      | ((if $better == "higher" then ($was - $now) else ($now - $was) end) / $was * 100) as $worse
      | (($k | endswith("_ms")) and ((if $now > $was then $now - $was else $was - $now end) < 1)) as $noise
      | { key: $k, was: $was, now: $now, worse: $worse, noise: $noise, failed: ($worse > $max and ($noise | not)) } ]
  | (.[] | "\(if .failed then "REGRESSION" elif .noise and .worse > $max then "noise" else "ok" end)\t\(.key)\tmain \(.was)\tnow \(.now)\t\((.worse * 10 | round) / 10)% worse"),
    (if any(.[]; .failed) then "budget comparison: regression over \($max)% against main" else "budget comparison: no regression over \($max)%" end)
')
echo "$report"
last_line=$(tail -1 <<<"$report")
[[ "$last_line" == "budget comparison: no regression"* ]]
