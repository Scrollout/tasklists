#!/usr/bin/env bash
# Principle IV: dependencies point inward only, and test support never ships.
#   - domain has no async runtime, database, HTTP framework, or test crate
#   - features depends on neither repository nor api
#   - no crate depends on testkit as a normal (non-dev) dependency
#   - only domain depends on verus-trusted; only domain, api, and verus-trusted depend on vstd; each
#     only optionally (constitution XI: proof code never ships)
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
for banned in tokio sqlx axum proptest; do
    if grep -qx "$banned" <<<"${tree[domain]}"; then
        echo "domain must not depend on $banned" >&2
        fail=1
    fi
done
for banned in repository api; do
    if grep -qx "$banned" <<<"${tree[features]}"; then
        echo "features must not depend on $banned" >&2
        fail=1
    fi
done
for crate in domain features repository api; do
    if grep -qx testkit <<<"${tree[$crate]}"; then
        echo "$crate must not depend on testkit outside [dev-dependencies]" >&2
        fail=1
    fi
done

# Proof dependencies: every (package, dependency) pair on vstd or verus-trusted must be allowed.
meta=$(cargo metadata --offline --no-deps --format-version 1) || {
    echo "check-layers: 'cargo metadata' failed" >&2
    exit 2
}
rows=$(jq -r '.packages[] | .name as $p | .dependencies[] | select(.name == "vstd" or .name == "verus-trusted") | "\($p) \(.name) \(.optional)"' <<<"$meta")
while read -r pkg dep optional; do
    [[ -n "$pkg" ]] || continue
    if [[ "$optional" == true ]] && { [[ "$pkg" == domain ]] || [[ "$pkg" =~ ^(api|verus-trusted)$ && "$dep" == vstd ]]; }; then
        continue
    fi
    echo "$pkg must not depend on $dep (only domain, optionally; api and verus-trusted on vstd, optionally)" >&2
    fail=1
done <<<"$rows"

[[ $fail -eq 0 ]] && echo "check-layers: ok"
exit $fail
