#!/usr/bin/env bash
# Principle IV: dependencies point inward only, and test support never ships.
#   - domain has no async runtime, database, HTTP framework, or test crate
#   - features depends on neither repository nor api
#   - no crate depends on testkit as a normal (non-dev) dependency
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0
# Normal (non-dev) dependency names per crate. Collected in the main shell so a `cargo tree`
# failure aborts the gate: an empty list must never read as "no banned dependency".
declare -A tree
for crate in domain features repository api; do
    out=$(cargo tree --offline -p "$crate" -e normal --prefix none --format '{p}') || {
        echo "check-layers: 'cargo tree -p $crate' failed" >&2
        exit 2
    }
    tree[$crate]=$(awk '{print $1}' <<<"$out" | sort -u)
done
deps() { printf '%s\n' "${tree[$1]}"; }

for banned in tokio sqlx axum proptest; do
    if deps domain | grep -qx "$banned"; then
        echo "domain must not depend on $banned" >&2
        fail=1
    fi
done
for banned in repository api; do
    if deps features | grep -qx "$banned"; then
        echo "features must not depend on $banned" >&2
        fail=1
    fi
done
for crate in domain features repository api; do
    if deps "$crate" | grep -qx testkit; then
        echo "$crate must not depend on testkit outside [dev-dependencies]" >&2
        fail=1
    fi
done

[[ $fail -eq 0 ]] && echo "check-layers: ok"
exit $fail
