#!/usr/bin/env bash
# Fail when the spec copy of the OpenAPI contract differs from the live one.
# Live: openapi/openapi.yaml. Copy: specs/001-tasklists-tracer/contracts/openapi.yaml.
# A missing file fails the gate (exit 2).
set -euo pipefail
cd "$(dirname "$0")/.."

live=openapi/openapi.yaml
copy=specs/001-tasklists-tracer/contracts/openapi.yaml

for f in "$live" "$copy"; do
    if [[ ! -f "$f" ]]; then
        echo "check-openapi-copies: $f is missing" >&2
        exit 2
    fi
done

if ! diff -u "$live" "$copy" >&2; then
    echo "check-openapi-copies: $copy differs from $live" >&2
    echo "Edit $live, then run: cp $live $copy" >&2
    exit 1
fi
