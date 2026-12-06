#!/usr/bin/env bash
# Check that a Spec Kit tasks.md follows the tracer-bullet order of the tracer-tasks preset.
#
# Usage:
#   check-tracer-tasks.sh FILE...        check the given tasks.md files
#   check-tracer-tasks.sh --features DIR check DIR/NNN-*/tasks.md for NNN >= FIRST_CHECKED_FEATURE
#
# Settings (environment):
#   FIRST_CHECKED_FEATURE (default 1): first feature number built with the preset; older
#     features are skipped by --features
#   MAX_TASKS_BEFORE_END_TO_END (default 25): tasks allowed before the first
#     "**End to end**:" task
#
# Rules (presets/tracer-tasks/templates/tasks-template.md):
#   - Story phases ("## Phase N: User Story M - ...") hold only "### Slice: ..." and
#     "### Increment: ..." groups; the first story phase opens with "### Slice:"
#   - Each group has work first and an "**End to end**:" task last
#   - The first "**End to end**:" task comes within MAX_TASKS_BEFORE_END_TO_END tasks
#   - Phases after the stories (e.g. "Phase N: Convergence" from /speckit-converge) are
#     not checked
# Prints one line per problem ("FILE: problem") and exits 1 if there is any; 2 on misuse.
set -euo pipefail

FIRST_CHECKED_FEATURE="${FIRST_CHECKED_FEATURE:-1}"
MAX_TASKS_BEFORE_END_TO_END="${MAX_TASKS_BEFORE_END_TO_END:-25}"

check_file() {
  awk -v file="$1" -v max_runway="$MAX_TASKS_BEFORE_END_TO_END" '
    function problem(msg) { print file ": " msg; failed = 1 }
    function task_id() {
      if (match($0, /T[0-9]+/)) return substr($0, RSTART, RLENGTH)
      return "?"
    }
    function close_group() {
      if (group == "") return
      if (!group_e2e) problem(story ": group \"" group "\" has no **End to end**: task")
      else if (!group_work) problem(story ": group \"" group "\" has no work before its **End to end**: task")
      group = ""
    }
    /^#+[ \t]+Tracer Tasks[ \t]*$/ { problem("\"Tracer Tasks\" section left in the output") }
    /^## / {
      close_group()
      in_story = 0
      if ($0 ~ /^## Phase / && $0 ~ /User Story [0-9]+/) {
        match($0, /User Story [0-9]+/)
        story = substr($0, RSTART, RLENGTH)
        in_story = 1; stories++; groups_in_story = 0; bad_group = 0
      }
      next
    }
    /^### / {
      if (!in_story) next
      close_group()
      heading = $0
      sub(/[ \t]+$/, "", heading)
      if (heading ~ /^### (Slice|Increment):/) {
        groups_in_story++
        if (stories == 1 && groups_in_story == 1 && heading !~ /^### Slice:/)
          problem(story ": first group is not \"### Slice:\"")
        group = heading; group_e2e = 0; group_work = 0; bad_group = 0
      } else {
        bad_group = 1
        problem(story ": subheading \"" heading "\" splits the story by task type or layer; use \"### Slice:\" or \"### Increment:\"")
      }
      next
    }
    /^\*\*Checkpoint\*\*/ { close_group(); next }
    /^- \[[ xX]\] T[0-9]+/ {
      tasks++
      e2e = index($0, "**End to end**:") > 0
      if (e2e && !first_e2e) { first_e2e = tasks; first_e2e_id = task_id() }
      if (!in_story) next
      if (group == "" && bad_group) next
      if (group == "") {
        problem(story ": task " task_id() " is outside a \"### Slice:\" or \"### Increment:\" group")
        next
      }
      if (e2e) group_e2e = 1
      else if (group_e2e) problem(story ": task " task_id() " comes after its group'"'"'s **End to end**: task")
      else group_work = 1
    }
    END {
      close_group()
      if (!stories) problem("no user story phase (\"## Phase N: User Story M - ...\")")
      if (!first_e2e) problem("no **End to end**: task")
      else if (first_e2e - 1 > max_runway)
        problem("first **End to end**: task is " first_e2e_id ", task " first_e2e " in the file; the limit is " max_runway " tasks before it")
      exit failed
    }
  ' "$1"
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
  "")
    echo "usage: $0 FILE... | --features DIR" >&2
    exit 2
    ;;
  *)
    for tasks in "$@"; do
      check_file "$tasks" || status=1
    done
    ;;
esac
exit "$status"
