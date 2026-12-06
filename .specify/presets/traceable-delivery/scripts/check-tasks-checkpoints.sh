#!/usr/bin/env bash
# Check a Spec Kit tasks.md for the traceable-delivery preset's tasks.
#
# Usage:
#   check-tasks-checkpoints.sh FILE...        check the given tasks.md files
#   check-tasks-checkpoints.sh --features DIR check DIR/NNN-*/tasks.md for NNN >= FIRST_CHECKED_FEATURE
#   check-tasks-checkpoints.sh --late FILE    count tasks added after FILE was first committed
#
# FIRST_CHECKED_FEATURE (default 1): first feature number built with the preset; older
# features are skipped.
#
# Tasks are found by their bold lead-ins only (presets/traceable-delivery/templates/
# tasks-template.md), e.g. "- [ ] T008 [US1] **Local checks**: ...":
#   Setup:             **Tooling parity**:
#   Foundational:      **Security mapping**:
#   First story phase: **Walking skeleton**: as its first task
#   Each story phase:  story work, then **Local checks**:, **Scoped review**:,
#                      **Decisions recorded**:, **Fault tests**: in that order (**Finding**:
#                      tasks may follow any of them), then the phase's **Checkpoint** line
# Phases after the last story (e.g. "Phase N: Convergence" from /speckit-converge) are not
# checked. Prints one line per problem ("FILE: problem") and exits 1 if there is any.
set -euo pipefail

FIRST_CHECKED_FEATURE="${FIRST_CHECKED_FEATURE:-1}"

check_file() {
  awk -v file="$1" '
    function finish_story(   k) {
      if (!in_story) return
      for (k = 1; k <= 4; k++)
        if (!have[k]) problem(story ": no **" ck[k] "**: task")
      if (out_of_order) problem(story ": story-end tasks out of order (" ck[1] ", " ck[2] ", " ck[3] ", " ck[4] ")")
      if (stories == 1 && !walking) problem(story ": no **Walking skeleton**: task as its first task")
      in_story = 0
    }
    function problem(msg) { print file ": " msg; failed = 1 }
    function task_id() {
      if (match($0, /T[0-9]+/)) return substr($0, RSTART, RLENGTH)
      return "?"
    }
    BEGIN {
      ck[1] = "Local checks"; ck[2] = "Scoped review"; ck[3] = "Decisions recorded"; ck[4] = "Fault tests"
    }
    /^#+[ \t]+Traceable Delivery Tasks/ { problem("\"Traceable Delivery Tasks\" section left in the output") }
    /^## Phase / {
      finish_story()
      kind = "other"
      if ($0 ~ /User Story [0-9]+/) {
        match($0, /User Story [0-9]+/)
        story = substr($0, RSTART, RLENGTH)
        kind = "story"; in_story = 1; stories++
        delete have; last_k = 0; started = 0; out_of_order = 0; after_line = 0; story_tasks = 0
      } else if ($0 ~ /Setup/) {
        kind = "setup"
      } else if ($0 ~ /Foundational/) {
        kind = "foundational"
      }
      next
    }
    /^\*\*Checkpoint\*\*/ { if (kind == "story") after_line = 1; next }
    /^- \[[ xX]\] T[0-9]+/ {
      if (index($0, "**Tooling parity**:") && kind == "setup") parity = 1
      if (index($0, "**Security mapping**:") && kind == "foundational") security = 1
      if (kind != "story") next
      story_tasks++
      if (stories == 1) {
        if (index($0, "**Walking skeleton**:")) {
          if (story_tasks == 1) walking = 1
          else problem(story ": task " first_task " comes before **Walking skeleton**:")
          walking = 1
        }
        if (story_tasks == 1) first_task = task_id()
      }
      if (after_line) problem(story ": task " task_id() " comes after the **Checkpoint** line")
      k = 0
      for (i = 1; i <= 4; i++) if (index($0, "**" ck[i] "**:")) k = i
      if (k) {
        if (k < last_k) out_of_order = 1
        last_k = k; have[k] = 1; started = 1
      } else if (!index($0, "**Finding**:") && started) {
        problem(story ": task " task_id() " comes after the story-end tasks; put story work before **" ck[1] "**:")
      }
    }
    END {
      finish_story()
      if (!parity) problem("Setup: no **Tooling parity**: task")
      if (!security) problem("Foundational: no **Security mapping**: task")
      if (!stories) problem("no user story phase (\"## Phase N: User Story M - ...\")")
      exit failed
    }
  ' "$1"
}

# Late tasks: task IDs in FILE now that were not in the first committed version, by phase.
count_late() {
  local tasks="$1" dir name first
  dir="$(dirname "$tasks")"
  name="$(basename "$tasks")"
  first="$({ git -C "$dir" log --diff-filter=A --format=%H -- "$name" 2>/dev/null || true; } | tail -1)"
  if [[ -z "$first" ]]; then
    echo "$tasks: not committed; late tasks are counted from git history" >&2
    exit 2
  fi
  git -C "$dir" show "$first:./$name" | grep -oE '^- \[[ xX]\] T[0-9]+' | grep -oE 'T[0-9]+$' |
    awk -v total_file="$tasks" '
      FNR == NR { planned[$0] = 1; next }
      /^## Phase / { phase = $0; sub(/^## /, "", phase) }
      /^- \[[ xX]\] T[0-9]+/ {
        total++
        match($0, /T[0-9]+/)
        if (!(substr($0, RSTART, RLENGTH) in planned)) { late++; by[phase]++; order[phase] = order[phase] ? order[phase] : ++n }
      }
      END {
        printf "late tasks: %d of %d\n", late, total
        for (p in by) line[order[p]] = p ": " by[p]
        for (i = 1; i <= n; i++) print "  " line[i]
      }
    ' - "$tasks"
}

status=0
case "${1:-}" in
  --features)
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
    ;;
  --late)
    count_late "${2:?usage: $0 --late FILE}"
    ;;
  "")
    echo "usage: $0 FILE... | --features DIR | --late FILE" >&2
    exit 2
    ;;
  *)
    for tasks in "$@"; do
      check_file "$tasks" || status=1
    done
    ;;
esac
exit "$status"
