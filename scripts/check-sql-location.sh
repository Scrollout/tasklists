#!/usr/bin/env bash
# Principle IX: SQL lives only in .sql files under crates/repository/{queries,migrations,seeds}
# and crates/repository/tests/queries. Fail on SQL keywords in Rust, TypeScript, or Svelte
# sources anywhere (repository .rs files included).
set -euo pipefail
cd "$(dirname "$0")/.."

# HTTP method constants (e.g. `Method::DELETE`) are not SQL.
pattern='(?<!Method::)\b(SELECT|INSERT|UPDATE|DELETE)\b'
matches=$(git ls-files --cached --others --exclude-standard -- '*.rs' '*.ts' '*.svelte' \
    | grep -v -E '^(crates/repository/(queries|migrations|seeds|tests/queries)/|ui/src/lib/(generated|paraglide)/)' \
    | xargs -r grep -n -P "$pattern" || true)

if [[ -n "$matches" ]]; then
    echo "SQL keywords found outside crates/repository/{queries,migrations,seeds,tests/queries}:" >&2
    echo "$matches" >&2
    exit 1
fi
echo "check-sql-location: ok"
