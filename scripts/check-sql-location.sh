#!/usr/bin/env bash
# Principle IX: SQL lives only in .sql files under crates/repository/{queries,migrations,seeds}
# and crates/repository/tests/queries. Fail on SQL keywords in Rust, TypeScript, or Svelte
# sources anywhere (repository .rs files included).
# A failing file listing or search fails the gate (exit 2); it never reads as "no matches".
set -euo pipefail
cd "$(dirname "$0")/.."

# HTTP method constants (e.g. `Method::DELETE`) are not SQL.
pattern='(?<!Method::)\b(SELECT|INSERT|UPDATE|DELETE)\b'
excluded='^(crates/repository/(queries|migrations|seeds|tests/queries)/|ui/src/lib/(generated|paraglide)/)'

listing=$(git ls-files --cached --others --exclude-standard -- '*.rs' '*.ts' '*.svelte')
if [[ -z "$listing" ]]; then
    echo "check-sql-location: no source files listed; refusing to pass" >&2
    exit 2
fi
mapfile -t listed <<<"$listing"
files=()
for file in "${listed[@]}"; do
    [[ "$file" =~ $excluded ]] || files+=("$file")
done

# grep exits 1 for "no match" (fine) and 2 or more for an error (fail loudly).
status=0
matches=$(grep -n -P "$pattern" -- "${files[@]}") || status=$?
if [[ $status -gt 1 ]]; then
    echo "check-sql-location: search failed (grep exit $status)" >&2
    exit 2
fi

if [[ -n "$matches" ]]; then
    echo "SQL keywords found outside crates/repository/{queries,migrations,seeds,tests/queries}:" >&2
    echo "$matches" >&2
    exit 1
fi
echo "check-sql-location: ok"
