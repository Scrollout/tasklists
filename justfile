# Tasklists task runner. CI calls these same recipes (constitution: tooling parity).
# Linters, TLC, Schemathesis, Playwright targets, and k6 run in digest-pinned containers.

set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments := true

# Rootless Docker sockets live outside /var/run; testcontainers needs DOCKER_HOST.
export DOCKER_HOST := env("DOCKER_HOST", `docker context inspect --format '{{.Endpoints.docker.Host}}' 2>/dev/null || echo unix:///var/run/docker.sock`)
export SQLX_OFFLINE := "true"

postgres_image := "postgres:18-alpine@sha256:0115267ab5a509022df9319c77be365cef335adb71556c75f60f5360ee247e71"
sqlfluff_image := "sqlfluff/sqlfluff:latest@sha256:1b2922dfbca4b62ab7a560af69e9691abb2c120edd2832d724370bae18451dfa"
spectral_image := "stoplight/spectral:6@sha256:3b05e6cd9d43375c454cc0c022e91b3285851043b05c3e738342ea3f84cde76d"
hadolint_image := "hadolint/hadolint:latest-alpine@sha256:a1d49ae1a4e83c1dbad26b8c1ad7588c8bd1e04f4866b34ad3cac50335198552"
gitleaks_image := "zricethezav/gitleaks:latest@sha256:c00b6bd0aeb3071cbcb79009cb16a60dd9e0a7c60e2be9ab65d25e6bc8abbb7f"
trivy_image := "aquasec/trivy:latest@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36"
# Trivy vulnerability database and check bundle cache (gitignored).
trivy_fs := "docker run --rm -v \"$PWD\":/work:ro -v \"$PWD/.cache/trivy\":/root/.cache/trivy -w /work " + trivy_image
shellcheck_image := "koalaman/shellcheck:v0.12.0@sha256:58f379f5dc85dd049c9795f66706745f7cf9c8638f5149f4a5b87c0d42de4149"
actionlint_image := "rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667"
zizmor_image := "ghcr.io/zizmorcore/zizmor:1.33.1@sha256:ecd3ffe6158de1322e05a044ed43749bee12b1dccb7e1a7859bc6ac4b2a1c516"
squawk_image := "ghcr.io/sbdchd/squawk:2.74.0@sha256:54319ad1c14de54abc3471029c62d7eccd485dddff31dad96238384f7a89d1d4"
semgrep_image := "semgrep/semgrep:1.188.0@sha256:6b9720fe4840fd9469f9189ce61a8cfa5ff6200c786e7ef5a822c3ec58f880c8"
structure_test_image := "gcr.io/gcp-runtimes/container-structure-test:latest@sha256:377f9a9bc00376b9fa6dc6a3a020dbe40e84ebe9481b71969aa3ff9d1c9ea17e"

tla_version := "v1.7.4"
tla_sha256 := "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88"

# Verus (constitution XI). A Verus upgrade changes version, hash, Rust toolchain, and the vstd pin in
# crates/domain/Cargo.toml together; Dependabot does not track them.
verus_version := "0.2026.11.29.f823b28"
verus_zip_sha256 := "1cb9ec46bb68674a46697f1abb50b2471eda7bd91604cc5fca616821678acb16"
verus_rust_toolchain := "1.100.0"
# The one Verus build directory (every Verus recipe and script uses this name).
verus_target_dir := "target/verus"
# The crates Verus checks (gate 10); verify-proofs and the planted-bug runner read this one list.
verus_packages := "domain api"
verus_cache_dir := env("VERUS_CACHE_DIR", ".cache/verus/" + verus_version)

# Image under test. CI gates 7-9 set API_IMAGE to the registry reference pinned by digest (the image
# gate 6 built and checked); compose.yaml reads the same variable, so nothing is rebuilt there.
api_image := env("API_IMAGE", "tasklists-api:latest")
# CI gate 9 on pull requests: the `main` image measured on the same runner (empty: no such run).
perf_baseline_image := env("PERF_BASELINE_IMAGE", "")
# Test thresholds (constitution Principle III): line coverage and domain mutation score, percent.
coverage_core_min := "90"
coverage_all_min := "80"
mutation_min := "80"
# Parallel cargo-mutants builds; each copies the workspace into a scratch directory.
mutants_jobs := "4"
# UI initial JavaScript budget (Principle VII): 50 KB gzip.
ui_js_budget_bytes := "51200"
sonar_scanner_image := "sonarsource/sonar-scanner-cli@sha256:8bb84373f00346f9a579adb7ccb2999f8cd050ab7167fa9ae08a16069de03c84"
lhci_image := "patrickhulce/lhci-client@sha256:7ee0fbc12ccff6b399eb0a0c3ffaf944a67ad1a9dc71819235545cdfe2f9ea1b"
compose_network := "tasklists_default"
perf_api_url := "http://localhost:8080/api/v1"
perf_ready_url := "http://localhost:8080/health/ready"
# Image budget (constitution Principle VII): 25 MB uncompressed.
image_budget_bytes := "26214400"

# Run in a container with the repository mounted read-only; git may read it as any user.
docker_ro := "docker run --rm -v \"$PWD\":/work:ro -w /work -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0=*"

# Architecture documentation bundle (spec 006, contracts/docs-check.md).
docs_bundle := "docs/architecture"
# OKF v0.3: one commit for the copied skills (.claude/skills/okf-*), the validator, and the viewer.
okf_commit := "527e81aff55992be21507e97004286789126f88c"
# The OKF tools are tool-mandated Python: they run only in this container (research R5, R12).
okf_python_image := "python:3.13-alpine@sha256:758d04216452bb905dc25d2c34792b88c111eb4306b754a4cabb655293fca8a5"
okf_pyyaml := "pyyaml==6.0.4 --hash=sha256:a56491babf0d976625807953bd192dd9de973fccb3270e77b1a795b152a26175"
okf_repository := "https://github.com/open-knowledge-format/open-knowledge-format.git"
# Shell text for the OKF container: install the pinned PyYAML into /opt/pyyaml, or exit 2.
okf_install_pyyaml := "printf \"%s\\n\" \"$OKF_PYYAML\" > /tmp/requirements.txt && pip install --quiet --disable-pip-version-check --root-user-action=ignore --no-cache-dir --only-binary :all: --require-hashes --target /opt/pyyaml -r /tmp/requirements.txt >&2 || exit 2"

default: lint test

# Generated code (never committed): UI client, limits, messages. Rust needs none.
generate:
    cd ui && npm ci --no-audit --no-fund && npm run generate

# Build the API image (compiles Rust and the UI inside the image, Principle X).
build:
    docker compose build api

# Start the app and wait for /health/ready.
up: env-file
    docker compose up -d --wait api db

down:
    docker compose --profile test --profile contract --profile perf --profile dev down

# Also removes the database volume.
down-clean:
    docker compose --profile test --profile contract --profile perf --profile dev down -v

# Load demo data (dev profile only).
seed: env-file
    docker compose --profile dev run --rm seed

[private]
env-file:
    [[ -f .env ]] || cp .env.example .env

# CI gate 1: format, lint, static analysis, SQL location, layers, secrets, sqlx metadata, commit
# messages. Needs cargo-machete@0.10.1 and sqlx-cli (versions: .github/workflows/ci.yml).
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo deny check
    cargo machete
    just sqlx-check
    {{docker_ro}} {{sqlfluff_image}} lint crates/repository/migrations crates/repository/queries crates/repository/seeds crates/repository/tests/queries
    {{docker_ro}} {{spectral_image}} lint --fail-severity=error openapi/openapi.yaml
    {{docker_ro}} {{hadolint_image}} hadolint Dockerfile
    docker compose --env-file .env.example config -q
    cd ui && npm run lint && npm run check && npm run knip
    just repo-checks
    just docs-check
    just docs-planted
    scripts/check-sql-location.sh
    scripts/check-layers.sh
    just rust-line-length
    just openapi-copies
    just squawk
    just actionlint
    just zizmor
    just semgrep
    just shellcheck
    just trivy-ui
    {{docker_ro}} {{gitleaks_image}} git --no-banner --redact /work
    # Pull-request checkouts have `origin/main` but no local `main`; local clones may have no remote.
    ui/node_modules/.bin/commitlint --config commitlint.config.mjs --from "$(git merge-base origin/main HEAD 2>/dev/null || git merge-base main HEAD)" --to HEAD

# Repository-level checks (Vitest, node environment): scripts, CI decisions, proofs, trusted list.
repo-checks:
    cd ui && npx vitest run --config vitest.repo.config.ts --passWithNoTests

# Architecture documentation (spec 006, contracts/docs-check.md): OKF conformance, the graph view,
# then the project checks of the bundle. No report of an earlier run remains.
docs-check:
    rm -rf target/docs-check
    just docs-validate
    just docs-graph
    cd ui && npx vitest run --config vitest.docs.config.ts

# OKF validator of the copied okf-generate skill, warnings as failures. Exit: 0 conformant,
# 1 findings, 2 could not run. The report also goes to target/docs-check/validate.txt (us2_01).
docs-validate:
    #!/usr/bin/env bash
    set -uo pipefail
    mkdir -p target/docs-check
    {{docker_ro}} -e OKF_PYYAML="{{okf_pyyaml}}" {{okf_python_image}} sh -c '{{okf_install_pyyaml}}; \
        PYTHONPATH=/opt/pyyaml exec python3 .claude/skills/okf-generate/scripts/validate.py --strict "$1"' \
        sh "{{docs_bundle}}" | tee target/docs-check/validate.txt
    exit "${PIPESTATUS[0]}"

# Graph view of the bundle (research R7): the OKF viewer at okf_commit, with only PyYAML. Writes
# docs/architecture/viz.html (generated, not committed) and, from the lifecycle fixture,
# target/docs-graph/lifecycle-viz.html. The container sends the pages as a tar stream, so the host
# user owns them.
docs-graph:
    #!/usr/bin/env bash
    set -euo pipefail
    okf=".cache/okf/{{okf_commit}}"
    if [ ! -d "$okf/.git" ]; then
        rm -rf "$okf"
        git init --quiet "$okf"
        git -C "$okf" fetch --quiet --depth 1 "{{okf_repository}}" "{{okf_commit}}"
        git -C "$okf" checkout --quiet --detach FETCH_HEAD
    fi
    head="$(git -C "$okf" rev-parse HEAD)"
    if [ "$head" != "{{okf_commit}}" ]; then
        echo "docs-graph: $okf is at $head, not {{okf_commit}}; delete it and run again" >&2
        exit 1
    fi
    rm -rf target/docs-graph
    mkdir -p target/docs-graph
    {{docker_ro}} -e OKF_PYYAML="{{okf_pyyaml}}" -e OKF_SRC="$okf/src" {{okf_python_image}} sh -c '{{okf_install_pyyaml}}; \
        mkdir /out && PYTHONPATH="/opt/pyyaml:$OKF_SRC" python3 -c "if True:
            import sys
            from pathlib import Path
            from reference_agent.viewer import generate_visualization
            for root, page in zip(sys.argv[1:], (\"viz.html\", \"lifecycle-viz.html\")):
                print(root, generate_visualization(Path(root), Path(\"/out\", page)), file=sys.stderr)
        " "$1" "$2" && tar -cf - -C /out .' \
        sh "{{docs_bundle}}" ui/tests/docs/fixtures/lifecycle | tar -xf - -C target/docs-graph
    mv target/docs-graph/viz.html "{{docs_bundle}}/viz.html"

# Every planted fault in tests/docs-planted/ must make the documentation check fail (spec 006
# FR-019, SC-006). Same runner as gate 10; scripts/docs-planted-check.sh runs the docs-check steps.
docs-planted:
    PLANTED_DIR=tests/docs-planted PROOF_CMD=scripts/docs-planted-check.sh scripts/check-planted-bugs.sh

# Rust lines longer than `max_width` in rustfmt.toml (rustfmt does not split string literals).
rust-line-length:
    scripts/check-rust-line-length.sh

# The spec copy of the OpenAPI contract must equal openapi/openapi.yaml.
openapi-copies:
    scripts/check-openapi-copies.sh

# npm lockfile scan of ui/ (dev dependencies included): HIGH/CRITICAL vulnerabilities fail, and so
# does any license outside the allow list in trivy.yaml. Config: trivy.yaml.
trivy-ui:
    mkdir -p .cache/trivy
    {{trivy_fs}} fs --config trivy.yaml --scanners vuln --include-dev-deps --severity HIGH,CRITICAL --exit-code 1 --quiet ui
    {{trivy_fs}} fs --config trivy.yaml --scanners license --include-dev-deps --severity UNKNOWN,LOW,MEDIUM,HIGH,CRITICAL --exit-code 1 --quiet ui

# Migration lint (PostgreSQL 18). Config and the excluded legacy migrations: .squawk.toml.
# Squawk expands the quoted pattern itself; with every file excluded it reports the pattern as
# unmatched, which `--no-error-on-unmatched-pattern` accepts.
squawk:
    {{docker_ro}} {{squawk_image}} --config .squawk.toml --no-error-on-unmatched-pattern 'crates/repository/migrations/*.sql'

# actionlint (workflow syntax and expressions) and zizmor (workflow security) over .github/workflows.
# zizmor runs offline with the strictest persona: online audits need a token and change with the
# GitHub API, so runs would not be reproducible.
actionlint:
    {{docker_ro}} {{actionlint_image}}

zizmor:
    {{docker_ro}} {{zizmor_image}} --offline --no-progress --persona auditor .github/workflows

# Semgrep CE with the vendored registry packs in .semgrep/ (rust, javascript/typescript,
# dockerfile, github-actions; no p/svelte pack exists; p/secrets is covered by gitleaks). Vendored
# so runs do not change when the registry does; no network and no metrics. Fails on ERROR findings.
# Paths excluded from the scan: .semgrepignore.
semgrep:
    docker run --rm -v "$PWD":/src:ro -w /src -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' --network none {{semgrep_image}} semgrep scan --config .semgrep/ --metrics=off --disable-version-check --quiet --error --severity ERROR .

# ShellCheck over scripts/*.sh and every `#!/usr/bin/env bash` recipe of this justfile.
# `just --dry-run` prints a recipe with its `{{...}}` interpolations resolved; each one is written
# to target/shellcheck/<recipe>.sh and checked as a script.
shellcheck:
    #!/usr/bin/env bash
    set -euo pipefail
    out=target/shellcheck
    rm -rf "$out" && mkdir -p "$out"
    recipes=$(just --dump --dump-format json | jq -r '.recipes | to_entries[] | select(.value.shebang) | .key')
    while read -r recipe; do
        just --no-deps --dry-run "$recipe" 2> "$out/$recipe.sh" > /dev/null
    done <<<"$recipes"
    {{docker_ro}} {{shellcheck_image}} scripts/*.sh "$out"/*.sh

# Fails if .sqlx/ query metadata is stale (needs a migrated database: started here).
sqlx-check:
    #!/usr/bin/env bash
    set -euo pipefail
    name="tasklists-sqlx-check-$$"
    password="sqlx-check-$$"
    docker run -d --rm --name "$name" -e POSTGRES_PASSWORD="$password" -p 127.0.0.1::5432 {{postgres_image}} >/dev/null
    trap 'docker rm -f "$name" >/dev/null' EXIT
    port=$(docker port "$name" 5432/tcp | head -1 | cut -d: -f2)
    export DATABASE_URL="postgres://postgres:$password@127.0.0.1:$port/postgres" SQLX_OFFLINE=false
    until docker exec "$name" pg_isready -U postgres -h 127.0.0.1 >/dev/null 2>&1; do sleep 0.5; done
    cargo sqlx migrate run --source crates/repository/migrations >/dev/null
    cd crates/repository && cargo sqlx prepare --check -- --all-targets

# Refresh .sqlx/ after a query change (same throwaway database as sqlx-check).
sqlx-prepare:
    #!/usr/bin/env bash
    set -euo pipefail
    name="tasklists-sqlx-prepare-$$"
    password="sqlx-prepare-$$"
    docker run -d --rm --name "$name" -e POSTGRES_PASSWORD="$password" -p 127.0.0.1::5432 {{postgres_image}} >/dev/null
    trap 'docker rm -f "$name" >/dev/null' EXIT
    port=$(docker port "$name" 5432/tcp | head -1 | cut -d: -f2)
    export DATABASE_URL="postgres://postgres:$password@127.0.0.1:$port/postgres" SQLX_OFFLINE=false
    until docker exec "$name" pg_isready -U postgres -h 127.0.0.1 >/dev/null 2>&1; do sleep 0.5; done
    cargo sqlx migrate run --source crates/repository/migrations >/dev/null
    cd crates/repository && cargo sqlx prepare -- --all-targets

# CI gates 2 and 3: unit, property, and use-case tests; API HTTP tests (testcontainers); then
# coverage and mutation thresholds (Principle III). testkit is test support: never measured.
# domain and features are measured on their own tests, before the API tests run.
test:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo llvm-cov clean --workspace
    cargo llvm-cov nextest --no-report -p domain -p features
    echo "line coverage: domain (minimum {{coverage_core_min}}%)"
    cargo llvm-cov report --summary-only --fail-under-lines {{coverage_core_min}} \
        --ignore-filename-regex '/crates/(api|features|repository|testkit)/'
    echo "line coverage: features (minimum {{coverage_core_min}}%)"
    cargo llvm-cov report --summary-only --fail-under-lines {{coverage_core_min}} \
        --ignore-filename-regex '/crates/(api|domain|repository|testkit)/'
    cargo llvm-cov --no-report -p api
    echo "line coverage: workspace without testkit (minimum {{coverage_all_min}}%)"
    cargo llvm-cov report --summary-only --fail-under-lines {{coverage_all_min}} --ignore-filename-regex '/crates/testkit/'
    # Exit 2 (missed) and 3 (timeout) still write outcomes; the score check decides.
    # --gitignore true: each copy skips ignored folders (node_modules, caches, agent worktrees),
    # which would not fit in a RAM-backed /tmp.
    cargo mutants -p domain --test-tool nextest --jobs {{mutants_jobs}} --output target --no-shuffle --gitignore true \
        || { rc=$?; [[ $rc -eq 2 || $rc -eq 3 ]]; }
    scripts/check-mutation-score.sh target/mutants.out/outcomes.json {{mutation_min}}
    (cd ui && npm test)
    just test-ui-planted

# Same runner as gate 10; scripts/ui-planted-check.sh runs one Vitest file per patch.
# Gates 2–3: every planted UI bug in ui/tests/planted/ must make its test file fail (spec 003 FR-014).
test-ui-planted:
    PLANTED_DIR=ui/tests/planted PROOF_CMD=scripts/ui-planted-check.sh scripts/check-planted-bugs.sh

# CI gate 5: repository integration tests against PostgreSQL 18, and the testkit container-cleanup
# tests (spec 004). Test processes remove their own containers; no trap here (FR-006).
test-repo:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test -p repository
    cargo test -p testkit --features containers

# Spec 004 quickstart Q3 (SC-002, SC-004): cargo-mutants over api and repository, one shard (`k/n`,
# 0-based, round-robin) per call. Too long for one machine (about 3 h): .github/workflows/mutants.yml
# runs the shards in parallel. Copies and their builds go to target/mutants-tmp, not to /tmp (13 GB,
# research R14). A mutant that makes a test hang (research R16): the nextest profile `mutants` ends
# the test after 120 s, so the mutant counts as caught. .cargo/mutants.toml skips the Verus-proved
# functions. Exit 2 (missed) and 3 (timeout) still write outcomes;
# `just mutants-api-repo-check` decides. No test container may remain after the run.
mutants-api-repo shard="0/1":
    #!/usr/bin/env bash
    set -euo pipefail
    shard="{{shard}}"
    [[ "$shard" =~ ^[0-9]+/[0-9]+$ ]] || { echo "shard must be k/n, e.g. 0/8" >&2; exit 2; }
    out="target/mutants-api-repo/${shard%/*}"
    rm -rf "$out"
    mkdir -p "$out" target/mutants-tmp
    TMPDIR="$PWD/target/mutants-tmp" NEXTEST_PROFILE=mutants \
        cargo mutants -p api -p repository --test-tool nextest \
        --jobs 1 --shard "$shard" --sharding round-robin --output "$out" --gitignore true \
        || { rc=$?; [[ $rc -eq 2 || $rc -eq 3 ]]; }
    left=$(docker ps -aq --filter label=tasklists.test | wc -l)
    echo "test containers left after the run: $left"
    [[ "$left" -eq 0 ]]

# Joins the shards in target/mutants-api-repo/ (scripts/check-mutants-api-repo.sh).
mutants-api-repo-check shards="1":
    scripts/check-mutants-api-repo.sh target/mutants-api-repo {{shards}}

# CI gate 4: TLC on every formal/*.tla that has a .cfg of the same name (zero violations, deadlock checking on).
# TLC runs on a copy in target/tlc/models/ (formal/ is not mounted). Output per model:
# target/tlc/<name>.log. On a violation the run stops and -generateSpecTE writes
# target/tlc/models/SpecTE.tla and SpecTE.cfg: the error trace as a spec that TLC re-runs.
# The folder is world-writable because the container runs as uid 65532.
# A .cfg whose first line reads "\* expect: no error, N distinct states" must give exactly N
# (a regression check, as tlaplus/Examples records state counts). Then every
# formal/<Model>_<variant>.cfg must make TLC report the property its expect line names.
tlc: tla-tools
    #!/usr/bin/env bash
    set -euo pipefail
    shopt -s nullglob
    models=(formal/*.tla)
    [[ ${#models[@]} -gt 0 ]] || { echo "no model in formal/" >&2; exit 1; }
    rm -rf target/tlc
    mkdir -p target/tlc/models
    chmod 777 target/tlc/models
    cp formal/*.tla formal/*.cfg target/tlc/models/
    for tla in "${models[@]}"; do
        name=$(basename "$tla" .tla)
        [[ -f "formal/$name.cfg" ]] || { echo "formal/$name.cfg is missing" >&2; exit 1; }
        echo "TLC: $name"
        docker compose --profile tlc run --rm tlc -workers auto -metadir /tmp/states -generateSpecTE \
            -config "/out/models/$name.cfg" "/out/models/$name.tla" 2>&1 | tee "target/tlc/$name.log"
        expected=$(sed -nE 's/^\\\* expect: no error, ([0-9]+) distinct states$/\1/p' "formal/$name.cfg")
        if [[ -n $expected ]] && ! grep -qE "^[0-9]+ states generated, $expected distinct states found, 0 states left on queue\.$" "target/tlc/$name.log"; then
            echo "TLC: $name: expected $expected distinct states (formal/$name.cfg); see target/tlc/$name.log" >&2
            exit 1
        fi
    done
    # Models that must fail, as tlaplus/Examples records expected failures: formal/<Model>_<variant>.cfg
    # with a first line "\* expect: <Property> violated". One worker, so the first violation is stable.
    for cfg in formal/*_*.cfg; do
        name=$(basename "$cfg" .cfg)
        model=${name%%_*}
        property=$(sed -nE 's/^\\\* expect: ([A-Za-z0-9_]+) violated$/\1/p' "$cfg")
        [[ -f "formal/$model.tla" && -n $property ]] || { echo "$cfg: needs formal/$model.tla and an expect line" >&2; exit 1; }
        echo "TLC (must fail): $name"
        docker compose --profile tlc run --rm tlc -workers 1 -metadir /tmp/states \
            -config "/out/models/$name.cfg" "/out/models/$model.tla" > "target/tlc/$name.log" 2>&1 || true
        grep -qE "^Error: (Invariant|Action property) $property is violated\.$" "target/tlc/$name.log" \
            || { echo "TLC: $name did not violate $property; see target/tlc/$name.log" >&2; exit 1; }
        echo "  $property violated, as expected"
    done

[private]
tla-tools:
    #!/usr/bin/env bash
    set -euo pipefail
    jar=.cache/tla/tla2tools.jar
    if [[ ! -f "$jar" ]] || ! echo "{{tla_sha256}}  $jar" | sha256sum -c --quiet 2>/dev/null; then
        mkdir -p .cache/tla
        curl -fsSL -o "$jar" "https://github.com/tlaplus/tlaplus/releases/download/{{tla_version}}/tla2tools.jar"
        echo "{{tla_sha256}}  $jar" | sha256sum -c --quiet
    fi

# CI gate 6: Trivy (no HIGH/CRITICAL), image size budget, container-structure-test.
image-check:
    #!/usr/bin/env bash
    set -euo pipefail
    size=$(docker image inspect --format '{{"{{"}}.Size{{"}}"}}' {{api_image}})
    echo "image size: $size bytes (budget {{image_budget_bytes}})"
    [[ "$size" -le {{image_budget_bytes}} ]]
    sock="${DOCKER_HOST#unix://}"
    docker run --rm -v "$sock":/var/run/docker.sock {{trivy_image}} image --quiet --exit-code 1 --severity HIGH,CRITICAL {{api_image}}
    docker run --rm -v "$sock":/var/run/docker.sock -v "$PWD/tests/container":/tests:ro {{structure_test_image}} test --image {{api_image}} --config /tests/structure-test.yaml

# CI gate 7: Schemathesis against the running container (contract profile).
contract: env-file
    #!/usr/bin/env bash
    set -euo pipefail
    trap 'docker compose --profile contract rm -sf api-contract >/dev/null' EXIT
    docker compose --profile contract run --rm contract

# CI gate 8: Playwright + axe-core on compose.yaml (test profile).
e2e *args: env-file
    docker compose stop api
    docker compose --profile test up -d --wait api-test db
    cd ui && npx playwright test "$@"

# Pseudo-locale run: every visible text must come from the message catalog.
e2e-pseudo *args: env-file
    docker compose stop api
    docker compose --profile test up -d --wait api-test db
    cd ui && E2E_LANG=en-XA npx playwright test pseudo-locale "$@"

# Optional SonarQube scan (not a CI gate): UI and Rust coverage, ESLint and Clippy reports, then
# the scanner.
# Needs SONAR_HOST_URL; the token comes from SONAR_TOKEN or ~/.config/tasklists/sonar-token.
# The repository is mounted at the same path, so report paths match inside the container.
sonar:
    #!/usr/bin/env bash
    set -euo pipefail
    : "${SONAR_HOST_URL:?set SONAR_HOST_URL, e.g. http://sonarqube.local:9000}"
    token="${SONAR_TOKEN:-$(cat "$HOME/.config/tasklists/sonar-token")}"
    rm -rf target/sonar && mkdir -p target/sonar
    (cd ui && npx vitest run --coverage --coverage.reportsDirectory=../target/sonar/coverage)
    # ESLint exits 1 when it reports problems (imported as issues) and 2 when it fails.
    (cd ui && npx eslint . --format json --output-file ../target/sonar/eslint.json) || [[ $? -eq 1 ]]
    # Rust (community-rust plugin): Clippy with the repo lint config, reported, not denied, so
    # every finding reaches SonarQube; line coverage from all crate tests except testkit.
    cargo clippy --workspace --all-targets --message-format=json > target/sonar/clippy.json
    cargo llvm-cov --workspace --exclude testkit --lcov --output-path target/sonar/rust.lcov
    # Rootless Docker maps container root to the current user, so the scanner can write its
    # work and cache folders under target/sonar.
    docker run --rm --user 0:0 -e SONAR_HOST_URL -e SONAR_TOKEN="$token" \
        -e SONAR_USER_HOME="$PWD/target/sonar/home" -v "$PWD":"$PWD" -w "$PWD" \
        {{sonar_scanner_image}} -Dsonar.projectBaseDir="$PWD" -Dsonar.working.directory=target/sonar/scannerwork

# Measures the image in `API_IMAGE`: load tests, budgets, Lighthouse. Writes <results>/summary.json.
# Used by `perf`; the results folder is replaced.
perf-measure results="target/perf": env-file
    #!/usr/bin/env bash
    set -euo pipefail
    results="{{results}}"
    rm -rf "$results" && mkdir -p "$results"
    scripts/check-ui-budget.sh {{api_image}} {{ui_js_budget_bytes}} > "$results/ui.json"
    # A freshly started API: start → ready and idle memory are measured on it.
    docker compose stop api
    docker compose --profile perf up -d --wait db
    docker compose --profile perf rm -sf api-test
    docker compose --profile perf up -d --no-deps api-test
    start_ready_ms=$(scripts/measure-start-ready.sh api-test {{perf_ready_url}})
    echo "start → ready: ${start_ready_ms} ms"
    # budgets.js first: it reads the idle memory before any load.
    for script in budgets sc002 sc003; do
        docker compose --profile perf run --rm -T -e START_READY_MS="$start_ready_ms" k6 \
            run --quiet "/scripts/$script.js" | tee "$results/$script.json"
    done
    # Lighthouse on the home page and a list page (sandbox off: Chrome runs inside the container).
    idempotency_key=$(cat /proc/sys/kernel/random/uuid)
    list=$(curl -fsS -X POST {{perf_api_url}}/lists -H 'Content-Type: application/json' \
        -H "Idempotency-Key: $idempotency_key" -H 'X-Forwarded-For: 10.255.255.1' \
        -d '{"title":"Lighthouse"}' | jq -r .id)
    docker run --rm --network {{compose_network}} -v "$PWD/tests/lighthouse":/config:ro -w /tmp {{lhci_image}} sh -c '
        lhci collect --config=/config/lighthouserc.json --url=http://api-test:8080/ --url="http://api-test:8080/lists/$0" >&2 || exit 1
        lhci assert --config=/config/lighthouserc.json >&2; status=$?
        lhci upload --config=/config/lighthouserc.json >&2
        cat /tmp/lhci/manifest.json
        exit $status' "$list" > "$results/lighthouse.json"
    jq -n --slurpfile ui "$results/ui.json" --slurpfile lh "$results/lighthouse.json" \
        --slurpfile b "$results/budgets.json" --slurpfile s2 "$results/sc002.json" --slurpfile s3 "$results/sc003.json" '
        { metrics: ($b[0].metrics + $s2[0].metrics + $s3[0].metrics + {
            ui_initial_js_gzip_bytes: { value: $ui[0].ui_initial_js_gzip_bytes, better: "lower" },
            lighthouse_performance: {
              value: ([$lh[0][] | select(.isRepresentativeRun) | .summary.performance] | min),
              better: "higher" } }) }' > "$results/summary.json"
    cat "$results/summary.json"

# CI gate 9: resource budgets and load tests (Principle VII, SC-002, SC-003; perf profile).
# Results go to target/perf/summary.json and are compared with the `main` baseline. If
# PERF_BASELINE_IMAGE is set (CI, pull requests): `main` is measured first on this machine with that
# image into target/perf-baseline, on a fresh database, so both runs share one runner. If not: the
# comparison uses target/perf-baseline/summary.json when it exists (CI fallback: the stored
# artifact of a `main` run) and is skipped otherwise.
perf: env-file
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ -n "{{perf_baseline_image}}" ]]; then
        echo "measuring main: {{perf_baseline_image}}"
        rm -rf target/perf-baseline
        API_IMAGE="{{perf_baseline_image}}" just perf-measure target/perf-baseline
        docker compose --profile perf down -v
        echo "measuring this change: {{api_image}}"
    fi
    just perf-measure target/perf
    scripts/compare-budgets.sh target/perf/summary.json target/perf-baseline/summary.json

# Installs the pinned Verus release and Rust toolchain (cached download, hash checked every run).
verus-tools:
    scripts/verus-tools.sh {{verus_version}} {{verus_zip_sha256}} {{verus_rust_toolchain}}

# Proof check (constitution XI): Verus proves the rules annotated in the crates of verus_packages.
# Only this recipe caps lints (Verus's own expansion contains `unsafe`, which the workspace forbids; research R2).
verify-proofs: verus-tools
    #!/usr/bin/env bash
    set -euo pipefail
    export PATH="$PWD/{{verus_cache_dir}}/verus-x86-linux:$PATH" RUSTUP_TOOLCHAIN={{verus_rust_toolchain}}
    export RUSTFLAGS=--cap-lints=warn CARGO_TARGET_DIR={{verus_target_dir}}
    packages=()
    for package in {{verus_packages}}; do packages+=(-p "$package"); done
    cargo verus focus -F verus "${packages[@]}"

# Every planted bug in proofs/planted/ must be rejected by the proof check (FR-008, FR-017, FR-019).
verify-planted: verus-tools
    #!/usr/bin/env bash
    set -euo pipefail
    export VERUS_BIN_DIR="$PWD/{{verus_cache_dir}}/verus-x86-linux" VERUS_RUST_TOOLCHAIN={{verus_rust_toolchain}}
    export VERUS_TARGET_DIR={{verus_target_dir}} VERUS_PACKAGES="{{verus_packages}}"
    scripts/check-planted-bugs.sh

# CI gate 10: code proofs and planted bugs (constitution XI). The same command runs locally and in CI.
verify: verus-tools verify-proofs verify-planted
