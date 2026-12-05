#!/usr/bin/env bash
# Fail on tracked Rust lines longer than `max_width` in rustfmt.toml. rustfmt does not split
# string literals, and its `error_on_line_overflow` is nightly-only; SonarQube flags such lines.
# Lists `file:line: length`. An unreadable setting or empty file list fails the gate (exit 2).
set -euo pipefail
cd "$(dirname "$0")/.."

max=$(sed -n 's/^max_width[[:space:]]*=[[:space:]]*\([0-9][0-9]*\).*/\1/p' rustfmt.toml)
if [[ -z "$max" ]]; then
    echo "check-rust-line-length: max_width not found in rustfmt.toml" >&2
    exit 2
fi

listing=$(git ls-files --cached --others --exclude-standard -- '*.rs')
if [[ -z "$listing" ]]; then
    echo "check-rust-line-length: no Rust files listed; refusing to pass" >&2
    exit 2
fi
mapfile -t files <<<"$listing"

# Count characters, not bytes, so multi-byte text (e.g. "→") is not over-counted.
violations=$(LC_ALL=C.UTF-8 awk -v max="$max" \
    'length($0) > max { printf "%s:%d: %d\n", FILENAME, FNR, length($0) }' "${files[@]}")
if [[ -n "$violations" ]]; then
    echo "check-rust-line-length: lines longer than $max characters:" >&2
    echo "$violations" >&2
    exit 1
fi
