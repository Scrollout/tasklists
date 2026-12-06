#!/usr/bin/env bash
# Check a Spec Kit tasks.md for the traceable-delivery preset's checkpoint tasks.
#
# Usage:
#   check-tasks-checkpoints.sh FILE...        check the given tasks.md files
#   check-tasks-checkpoints.sh --features DIR check DIR/NNN-*/tasks.md for NNN >= FIRST_CHECKED_FEATURE
#
# FIRST_CHECKED_FEATURE (default 1): first feature number built with the preset; older
# features are skipped.
#
# Tasks are found by their bold lead-ins only (presets/traceable-delivery/templates/
# tasks-template.md), e.g. "- [ ] T008 [US1] **Local checks**: ...":
#   Setup:            **Walking skeleton**:, **Tooling parity**:
#   Foundational:     **Security mapping**:
#   Each story phase: **Local checks**:, **Scoped review**:, **Document sync**:, **Fault tests**:
#                     last, in that order (**Finding**: tasks may sit between them), then the
#                     phase's **Checkpoint** line
#   After the last story phase: **Late-task count**:
# Prints one line per problem ("FILE: problem") and exits 1 if there is any.
set -euo pipefail

FIRST_CHECKED_FEATURE="${FIRST_CHECKED_FEATURE:-1}"

check_file() {
  awk -v file="$1" '
    function finish_story(   k) {
      if (!in_story) return
      for (k = 1; k <= 4; k++)
        if (!have[k]) problem(story ": no **" ck[k] "**: task")
      if (out_of_order) problem(story ": checkpoint tasks out of order (" ck[1] ", " ck[2] ", " ck[3] ", " ck[4] ")")
      in_story = 0
    }
    function problem(msg) { print file ": " msg; failed = 1 }
    function task_id(   id) {
      if (match($0, /T[0-9]+/)) return substr($0, RSTART, RLENGTH)
      return "?"
    }
    BEGIN {
      ck[1] = "Local checks"; ck[2] = "Scoped review"; ck[3] = "Document sync"; ck[4] = "Fault tests"
    }
    /^#+[ \t]+Tracer Checkpoints/ { problem("\"Tracer Checkpoints\" section left in the output") }
    /^## Phase / {
      finish_story()
      phase++
      kind = "other"
      if ($0 ~ /User Story [0-9]+/) {
        match($0, /User Story [0-9]+/)
        story = substr($0, RSTART, RLENGTH)
        kind = "story"; in_story = 1; stories++; last_story_phase = phase
        delete have; last_k = 0; started = 0; out_of_order = 0; after_line = 0
      } else if ($0 ~ /Setup/) {
        kind = "setup"
      } else if ($0 ~ /Foundational/) {
        kind = "foundational"
      }
      next
    }
    /^\*\*Checkpoint\*\*/ { if (kind == "story") after_line = 1; next }
    /^- \[[ xX]\] T[0-9]+/ {
      if (index($0, "**Walking skeleton**:") && kind == "setup") walking = 1
      if (index($0, "**Tooling parity**:") && kind == "setup") parity = 1
      if (index($0, "**Security mapping**:") && kind == "foundational") security = 1
      if (index($0, "**Late-task count**:") && kind != "story") late_phase[phase] = 1
      if (kind != "story") next
      if (after_line) problem(story ": task " task_id() " comes after the **Checkpoint** line")
      k = 0
      for (i = 1; i <= 4; i++) if (index($0, "**" ck[i] "**:")) k = i
      if (k) {
        if (k < last_k) out_of_order = 1
        last_k = k; have[k] = 1; started = 1
      } else if (!index($0, "**Finding**:") && started) {
        problem(story ": task " task_id() " comes after the checkpoint tasks; put story work before **" ck[1] "**:")
      }
    }
    END {
      finish_story()
      if (!walking) problem("Setup: no **Walking skeleton**: task")
      if (!parity) problem("Setup: no **Tooling parity**: task")
      if (!security) problem("Foundational: no **Security mapping**: task")
      if (!stories) {
        problem("no user story phase (\"## Phase N: User Story M - ...\")")
      } else {
        late = 0
        for (p in late_phase) if (p + 0 > last_story_phase) late = 1
        if (!late) problem("no **Late-task count**: task after the last story phase")
      }
      exit failed
    }
  ' "$1"
}

status=0
if [[ "${1:-}" == "--features" ]]; then
  dir="${2:?usage: $0 --features DIR}"
  checked=0
  for tasks in "$dir"/[0-9][0-9][0-9]-*/tasks.md; do
    [[ -f "$tasks" ]] || continue
    feature="$(basename "$(dirname "$tasks")")"
    (( 10#${feature:0:3} >= FIRST_CHECKED_FEATURE )) || continue
    echo "checking $feature"
    check_file "$tasks" || status=1
    checked=$((checked + 1))
  done
  (( checked > 0 )) || echo "no feature tasks.md from $(printf '%03d' "$FIRST_CHECKED_FEATURE") on; nothing to check"
else
  (( $# > 0 )) || { echo "usage: $0 FILE... | --features DIR" >&2; exit 2; }
  for tasks in "$@"; do
    check_file "$tasks" || status=1
  done
fi
exit "$status"
