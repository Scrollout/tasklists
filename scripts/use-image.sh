#!/usr/bin/env bash
# Makes the image that CI gate 6 built and checked available to gates 7-9 and prints the line that
# points compose and the justfile at it (API_IMAGE). Nothing is rebuilt.
#   MODE=registry  pull $REF (ghcr.io/<owner>/<repo>@sha256:<digest>): the digest pins the image.
#   MODE=artifact  pull requests from forks and Dependabot cannot write packages. Gate 6 saved
#                  the image as the `api-image` artifact (downloaded to $ARCHIVE_DIR); load it
#                  and compare its image ID with $IMAGE_ID, as reported by gate 6.
# Environment: MODE, REF, IMAGE_ID, ARCHIVE_DIR. Usage in a workflow step:
#   scripts/use-image.sh >> "$GITHUB_ENV"
set -euo pipefail

case "${MODE:?MODE is registry or artifact}" in
    registry)
        ref="${REF:?REF is the image reference with digest}"
        [[ "$ref" == *@sha256:* ]] || { echo "::error::image reference has no digest: $ref" >&2; exit 1; }
        docker pull --quiet "$ref" >&2
        echo "API_IMAGE=$ref"
        ;;
    artifact)
        expected="${IMAGE_ID:?IMAGE_ID is the image ID reported by gate 6}"
        docker load --quiet --input "${ARCHIVE_DIR:?ARCHIVE_DIR holds api-image.tar}/api-image.tar" >&2
        actual=$(docker image inspect --format '{{.Id}}' tasklists-api:latest)
        if [[ "$actual" != "$expected" ]]; then
            echo "::error::loaded image ID $actual differs from gate 6 ($expected)" >&2
            exit 1
        fi
        echo "API_IMAGE=tasklists-api:latest"
        ;;
    *)
        echo "::error::unknown MODE: $MODE" >&2
        exit 1
        ;;
esac
