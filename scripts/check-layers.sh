#!/usr/bin/env bash
# Principle IV: dependencies point inward only, and test support never ships.
#   - domain has no async runtime, database, HTTP framework, or test crate
#   - features depends on neither repository nor api
#   - no crate depends on testkit as a normal (non-dev) dependency
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0
deps() { cargo tree --offline -p "$1" -e normal --prefix none --format '{p}' 2>/dev/null | awk '{print $1}' | sort -u; }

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
