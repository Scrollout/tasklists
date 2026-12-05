#!/usr/bin/env bash
# Principle VII: API start → ready. Prints the milliseconds from the container's process start
# (Docker's State.StartedAt) to the first `200` from the readiness URL.
#   Usage: measure-start-ready.sh <compose service> <ready URL>
# The service must have been started just before; this script only measures.
set -euo pipefail

service="$1"
url="$2"
# Give up after this many seconds: far over the 1 s budget, so a slow start still reports.
give_up_seconds=60
poll_seconds=0.01

container=$(docker compose ps -q "$service")
started_at=$(docker inspect --format '{{.State.StartedAt}}' "$container")
started_ns=$(date -d "$started_at" +%s%N)
deadline=$((started_ns + give_up_seconds * 1000000000))
until curl -fs -o /dev/null --max-time 1 "$url"; do
    now_ns=$(date +%s%N)
    if [[ $now_ns -gt $deadline ]]; then
        echo "$service: not ready after ${give_up_seconds}s" >&2
        exit 1
    fi
    sleep "$poll_seconds"
done
ready_ns=$(date +%s%N)
echo $(((ready_ns - started_ns) / 1000000))
