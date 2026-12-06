#!/usr/bin/env bash
# CI gate 9 (Principle VII): find the `main` baseline so that `just perf` measures it on the same
# runner as the pull request. Shared-runner speed varies by up to 2x, so numbers from another
# runner are not comparable (CI run 47635109421).
#   pull request   pull gate 6's image of the last successful `main` run
#                  (ghcr.io/<owner>/<repo>:sha-<main sha>) and print `PERF_BASELINE_IMAGE=<ref@digest>`.
#                  If the pull fails (e.g. a fork without package read): FALLBACK, download the
#                  `perf-budgets` artifact of that run to target/perf-baseline/summary.json.
#   push to main   print nothing: `just perf` measures alone and CI stores the artifact.
# The outcome is also written to target/ci/perf-baseline.txt (read by scripts/ci-summary.sh).
# Environment: EVENT_NAME, GITHUB_REPOSITORY, GH_TOKEN. Usage in a workflow step:
#   scripts/perf-baseline.sh >> "$GITHUB_ENV"
set -euo pipefail

note_file=target/ci/perf-baseline.txt
mkdir -p target/ci

note() {
    echo "perf baseline: $1" >&2
    echo "$1" > "$note_file"
}

if [[ "${EVENT_NAME:?EVENT_NAME is the workflow event}" != "pull_request" ]]; then
    note "none: this run stores the baseline artifact (perf-budgets) for pull requests"
    exit 0
fi

repository="${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is <owner>/<repo>}"
main_run=$(gh run list --repo "$repository" --branch main --workflow ci.yml --status success \
    --limit 1 --json databaseId,headSha | jq -r '.[0] // empty | "\(.databaseId) \(.headSha)"')
if [[ -z "$main_run" ]]; then
    note "no successful main run yet: no baseline"
    exit 0
fi
read -r run_id main_sha <<<"$main_run"

tag="ghcr.io/${repository,,}:sha-$main_sha"
if docker pull --quiet "$tag" >&2; then
    ref=$(docker image inspect --format '{{index .RepoDigests 0}}' "$tag")
    note "main image $ref (main $main_sha, run $run_id) measured on this runner"
    echo "PERF_BASELINE_IMAGE=$ref"
    exit 0
fi

echo "::warning::cannot pull $tag; comparing with the stored artifact of main run $run_id" >&2
if gh run download "$run_id" --repo "$repository" --name perf-budgets --dir target/perf-baseline >&2; then
    note "FALLBACK: stored artifact from main run $run_id (main $main_sha), measured on another runner; timings may differ"
else
    note "FALLBACK failed: cannot pull $tag and main run $run_id has no perf-budgets artifact: no baseline"
fi
