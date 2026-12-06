#!/usr/bin/env bash
# Writes one section of the GitHub run summary (Markdown) to $GITHUB_STEP_SUMMARY, or to stdout
# when run locally. Each gate job calls it once for its own section; `ci-ok` calls it for the
# overview. A summary must never fail a job: the script always exits 0.
#   Usage: scripts/ci-summary.sh <mode> [log dir]
#   Modes: lint | test | tlc | repo | verify | image | contract | e2e | perf | overview
# Inputs (environment):
#   GATE_OUTCOME   outcome of the gate step: success | failure | cancelled | skipped
#   gate logs      <log dir>/gate-<id>.log, written with `tee` in .github/workflows/ci.yml
#   perf           target/perf/summary.json and the comparison lines in gate-9.log
#   image          IMAGE_REF, IMAGE_DIGEST, IMAGE_MODE (registry | artifact), IMAGE_TAG,
#                  IMAGE_ID, IMAGE_SIZE and IMAGE_BUDGET (bytes)
#   overview       RESULT_CHANGES, RESULT_LINT, RESULT_TEST, RESULT_TLC, RESULT_REPO,
#                  RESULT_VERIFY, RESULT_IMAGE, RESULT_CONTRACT, RESULT_E2E, RESULT_PERF (job results),
#                  PATHS_HEAVY, PATHS_FORMAL (true | false), PATHS_REASON, IMAGE_REF
# A missing log or file leaves its part out.
set -uo pipefail

mode="${1:-overview}"
logs="${2:-target/ci}"
out="${GITHUB_STEP_SUMMARY:-/dev/stdout}"

# Sets $result_label from a job or step result. (No command substitution: ShellCheck SC2312.)
result_label=""
result_text() {
    case "${1:-}" in
        success) result_label="✅ passed" ;;
        failure) result_label="❌ failed" ;;
        cancelled) result_label="⏹️ cancelled" ;;
        skipped) result_label="⏭️ skipped" ;;
        *) result_label="➖ not run" ;;
    esac
}

# Strip terminal colors so logs read well in Markdown.
plain() { sed -E 's/\x1b\[[0-9;]*[A-Za-z]//g' "$1"; }

# Sets $mb to a byte count in binary megabytes, two decimals.
mb=""
megabytes() { printf -v mb '%d.%02d MB' $(($1 / 1048576)) $((($1 % 1048576) * 100 / 1048576)); }

# Section heading, result, and (on failure) the end of the log.
head_section() { # <gate id> <title>
    local log="$logs/gate-$1.log"
    echo "### Gate $2"
    echo
    result_text "${GATE_OUTCOME:-}"
    echo "**Result:** $result_label"
    if [[ "${GATE_OUTCOME:-}" == "failure" && -f "$log" ]]; then
        echo
        echo "<details><summary>Last 40 log lines</summary>"
        echo
        echo '```text'
        plain "$log" | tail -n 40
        echo '```'
        echo
        echo "</details>"
    fi
}

section_test() {
    head_section 23 "2–3 · Tests, coverage, mutation score (\`just test\`)"
    local log="$logs/gate-23.log"
    [[ -f "$log" ]] || return 0
    echo
    echo "| Measure | Result |"
    echo "|---------|--------|"
    # `line coverage: <scope> (minimum N%)` is followed by a cargo-llvm-cov table; its TOTAL
    # row holds line coverage in column 10.
    plain "$log" | awk '/^line coverage: /{sub(/^line coverage: /, ""); scope=$0; next}
         /^TOTAL/ && scope != "" {printf "| Line coverage: %s | %s |\n", scope, $10; scope=""}'
    plain "$log" | grep -m1 '^mutation score: ' | sed 's/^mutation score: \(.*\)$/| Mutation score (domain) | \1 |/'
    plain "$log" | grep -m1 -E '^\s+Tests +[0-9]+ passed' | sed -E 's/^\s+Tests +(.*)$/| UI unit tests | \1 |/'
}

section_tlc() {
    head_section 4 "4 · TLC model checking (\`just tlc\`)"
    local log="$logs/gate-4.log"
    [[ -f "$log" ]] || return 0
    local lines
    lines=$(plain "$log" | grep -E 'No error has been found|states generated|Error:|Deadlock reached|Invariant .* is violated' | sed -E 's/^/- /')
    if [[ -n "$lines" ]]; then
        echo
        echo "$lines"
    fi
}

section_repo() {
    head_section 5 "5 · Repository integration tests (\`just test-repo\`)"
    local log="$logs/gate-5.log"
    [[ -f "$log" ]] || return 0
    echo
    # One `test result:` line per test binary; sum them.
    plain "$log" | awk '/^test result: /{p+=$4; f+=$6; i+=$8; n++}
        END { if (n > 0) printf "%d passed, %d failed, %d ignored across %d test binaries\n", p, f, i, n }'
}

section_verify() {
    head_section 10 "10 · Code proofs and planted bugs (\`just verify\`)"
    local log="$logs/gate-10.log"
    [[ -f "$log" ]] || return 0
    local lines
    lines=$(plain "$log" | grep -E '^verification results|^planted |check-planted-bugs:' | sed -E 's/^/- /')
    if [[ -n "$lines" ]]; then
        echo
        echo "$lines"
    fi
}

section_image() {
    head_section 6 "6 · Build image, Trivy, size, structure test (\`just image-check\`)"
    echo
    echo "| Item | Value |"
    echo "|------|-------|"
    [[ -n "${IMAGE_TAG:-}" ]] && echo "| Tag | \`${IMAGE_TAG}\` |"
    [[ -n "${IMAGE_REF:-}" ]] && echo "| Reference (pinned by digest) | \`${IMAGE_REF}\` |"
    [[ -n "${IMAGE_DIGEST:-}" ]] && echo "| Digest | \`${IMAGE_DIGEST}\` |"
    [[ -n "${IMAGE_ID:-}" ]] && echo "| Image ID | \`${IMAGE_ID}\` |"
    if [[ "${IMAGE_MODE:-}" == "registry" ]]; then
        echo "| Handoff | pushed to GHCR; gates 7–9 pull by digest |"
    elif [[ "${IMAGE_MODE:-}" == "artifact" ]]; then
        echo "| Handoff | artifact \`api-image\` (this pull request cannot write packages); gates 7–9 verify the image ID |"
    fi
    if [[ -n "${IMAGE_SIZE:-}" && -n "${IMAGE_BUDGET:-}" ]]; then
        local verdict="within budget"
        [[ "$IMAGE_SIZE" -le "$IMAGE_BUDGET" ]] || verdict="OVER BUDGET"
        local size_mb
        megabytes "$IMAGE_SIZE"
        size_mb="$mb"
        megabytes "$IMAGE_BUDGET"
        echo "| Size | $size_mb of $mb budget ($verdict) |"
    fi
    local log="$logs/gate-6.log"
    [[ -f "$log" ]] || return 0
    # Trivy runs with --quiet: it prints only findings ("Total: N (HIGH: …)").
    local findings
    findings=$(plain "$log" | grep -E '^Total: [0-9]+' | head -3 | paste -sd';' -)
    if [[ -n "$findings" ]]; then
        echo "| Trivy (HIGH, CRITICAL) | ❌ findings: $findings |"
    elif [[ "${GATE_OUTCOME:-}" == "success" ]]; then
        echo "| Trivy (HIGH, CRITICAL) | ✅ no findings |"
    fi
    local structure
    structure=$(plain "$log" | grep -E '^(Passes|Failures|Total tests):' | paste -sd' ' -)
    [[ -n "$structure" ]] && echo "| container-structure-test | ${structure} |"
}

section_contract() {
    head_section 7 "7 · Contract tests against the image (\`just contract\`)"
    local log="$logs/gate-7.log"
    [[ -f "$log" ]] || return 0
    local lines
    lines=$(plain "$log" | grep -E 'Test cases:|API Operations:|^=+ .* in [0-9.]+s =+$' | sed -E 's/^ +//; s/^/- /')
    if [[ -n "$lines" ]]; then
        echo
        echo "$lines"
    fi
}

section_e2e() {
    head_section 8 "8 · E2E, accessibility, pseudo-locale (\`just e2e\`, \`just e2e-pseudo\`)"
    local log="$logs/gate-8.log"
    [[ -f "$log" ]] || return 0
    # Playwright prints its counts once per run: first the E2E run, then the pseudo-locale run.
    local counts
    counts=$(plain "$log" | grep -E '^\s+[0-9]+ (passed|failed|flaky|skipped)' | sed -E 's/^\s+/- /')
    if [[ -n "$counts" ]]; then
        echo
        echo "$counts"
    fi
}

section_perf() {
    head_section 9 "9 · Load tests and resource budgets (\`just perf\`)"
    local perf="target/perf/summary.json" log="$logs/gate-9.log"
    if [[ -f "$perf" ]]; then
        echo
        echo "| Metric | Value | Better |"
        echo "|--------|-------|--------|"
        jq -r '.metrics | to_entries[] | select(.value.value != null)
               | "| \(.key) | \((.value.value * 100 | round) / 100) | \(.value.better) |"' "$perf"
    fi
    local source="target/ci/perf-baseline.txt"
    if [[ -f "$source" ]]; then
        local baseline
        baseline=$(< "$source")
        echo
        echo "**Baseline:** $baseline"
    fi
    [[ -f "$log" ]] || return 0
    local comparison
    comparison=$(plain "$log" | grep -m1 '^budget comparison: ')
    [[ -n "$comparison" ]] || return 0
    echo
    echo "**Comparison with \`main\`:** ${comparison#budget comparison: }"
    local rows
    rows=$(plain "$log" | grep -E $'^(ok|noise|REGRESSION)\t' | awk -F'\t' '
        { v = ($1 == "REGRESSION") ? "❌ regression" : (($1 == "noise") ? "ok (under 1 ms: noise)" : "ok")
          printf "| %s | %s | %s | %s | %s |\n", $2, $3, $4, $5, v }')
    if [[ -n "$rows" ]]; then
        echo
        echo "| Metric | main | now | Change | Verdict |"
        echo "|--------|------|-----|--------|---------|"
        echo "$rows"
    fi
}

section_overview() {
    echo "## CI result"
    echo
    echo "**Path filter:** ${PATHS_REASON:-unknown} (heavy gates: ${PATHS_HEAVY:-unknown})"
    if [[ -n "${IMAGE_REF:-}" ]]; then
        echo
        echo "**Image:** \`${IMAGE_REF}\`"
    fi
    echo
    echo "| Gate | Job result |"
    echo "|------|------------|"
    local rows=(
        "Changes · path filter|RESULT_CHANGES"
        "1 · Format and lint|RESULT_LINT"
        "2–3 · Tests, coverage, mutation score|RESULT_TEST"
        "4 · TLC model checking|RESULT_TLC"
        "5 · Repository integration tests|RESULT_REPO"
        "10 · Code proofs and planted bugs|RESULT_VERIFY"
        "6 · Build image, Trivy, size, structure test|RESULT_IMAGE"
        "7 · Contract tests|RESULT_CONTRACT"
        "8 · E2E and accessibility|RESULT_E2E"
        "9 · Load tests and resource budgets|RESULT_PERF"
    )
    local row name var
    for row in "${rows[@]}"; do
        name="${row%%|*}"
        var="${row##*|}"
        result_text "${!var:-}"
        echo "| $name | $result_label |"
    done
    if [[ "${PATHS_HEAVY:-}" == "false" ]]; then
        echo
        echo "Skipped gates are expected: the path filter found only documentation and specification changes."
    fi
    if [[ "${PATHS_FORMAL:-}" == "false" ]]; then
        echo
        echo "Gate 4 is skipped by design: no file of the formal model (formal/) changed."
    fi
}

{
    case "$mode" in
        lint) head_section 1 "1 · Format and lint (\`just lint\`)" ;;
        test) section_test ;;
        tlc) section_tlc ;;
        repo) section_repo ;;
        verify) section_verify ;;
        image) section_image ;;
        contract) section_contract ;;
        e2e) section_e2e ;;
        perf) section_perf ;;
        overview) section_overview ;;
        *) echo "ci-summary: unknown mode '$mode'" >&2 ;;
    esac
    echo
} >> "$out" 2>/dev/null
exit 0
