#!/usr/bin/env bash
# Principle VII: the UI's initial JavaScript is at most the budget (gzip bytes), measured on the
# bundle inside the API image, as served (precompressed .gz files, or gzip -9 if one is missing).
#   Usage: check-ui-budget.sh <image> <budget bytes>
# Initial JavaScript of a page = the modules index.html preloads, plus the layout node and the
# page's node, plus every module they import statically (dynamic import() is loaded later).
# Prints the largest page total as JSON on stdout: {"ui_initial_js_gzip_bytes": N}.
set -euo pipefail

image="$1"
budget="$2"

work=$(mktemp -d)
container=$(docker create "$image")
trap 'docker rm -f "$container" >/dev/null; rm -rf "$work"' EXIT
docker cp "$container:/app/ui" "$work/ui" >/dev/null
ui="$work/ui"
app="$ui/_app/immutable"

gzip_size() {
    if [[ -f "$1.gz" ]]; then wc -c <"$1.gz"; else gzip -9 -c "$1" | wc -c; fi
}

# Static imports of one module, as absolute paths.
imports_of() {
    local dir
    dir=$(dirname "$1")
    { grep -o -E '(from|import)"[^"]+\.js"' "$1" || true; } | sed -E 's/^(from|import)"//; s/"$//' |
        while read -r rel; do realpath -m "$dir/$rel"; done
}

# Total gzip bytes of the static import closure of the given modules.
closure_size() {
    local -A seen=()
    local queue=("$@") total=0 file next imports
    while [[ ${#queue[@]} -gt 0 ]]; do
        file="${queue[0]}"
        queue=("${queue[@]:1}")
        [[ -n "${seen[$file]:-}" ]] && continue
        seen[$file]=1
        total=$((total + $(gzip_size "$file")))
        imports=$(imports_of "$file")
        while read -r next; do [[ -z "$next" ]] || queue+=("$next"); done <<<"$imports"
    done
    echo "$total"
}

preload_hrefs=$(grep -o -E 'href="/_app/[^"]+\.js"' "$ui/index.html")
preload_paths=$(sed -E 's|^href="/|'"$ui"'/|; s/"$//' <<<"$preload_hrefs")
mapfile -t preloaded <<<"$preload_paths"
layout=$(ls "$app"/nodes/0.*.js)
largest=0
for node in "$app"/nodes/*.js; do
    [[ "$node" == "$layout" ]] && continue
    size=$(closure_size "${preloaded[@]}" "$layout" "$node")
    echo "initial JavaScript with $(basename "$node"): $size bytes gzip" >&2
    [[ "$size" -gt "$largest" ]] && largest=$size
done

echo "UI initial JavaScript: $largest bytes gzip (budget $budget)" >&2
echo "{\"ui_initial_js_gzip_bytes\": $largest}"
[[ "$largest" -le "$budget" ]]
