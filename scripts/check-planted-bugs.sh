#!/usr/bin/env bash
# Planted-bug re-check (constitution XI, spec FR-008, FR-017, FR-019): every patch in PLANTED_DIR
# is applied in a temporary worktree, and the proof check MUST reject it.
# UI planted bugs (spec 003 FR-014) use the same runner: `just test-ui-planted` sets
# PLANTED_DIR=ui/tests/planted and PROOF_CMD=scripts/ui-planted-check.sh, whose Vitest run must fail.
#
# Patch header (first line): `# <rule id> · <function> · <requirement>: <what the bug does>`.
# `cargo verus` re-checks `vstd` on every call (about 20 s), so one call per patch is too slow
# (research R6). Patches that target different functions are applied together, one Verus call per
# group; an error inside a patch's function (its doc comment, attributes, and body) rejects that
# patch. Errors stay local to the patched function: Verus checks callers against the specs of
# their callees, not their bodies. Groups run in parallel worktrees.
# Env: PLANTED_DIR   patch folder (default: proofs/planted)
#      PLANTED_JOBS  parallel jobs (default: number of CPUs, at most the number of groups)
#      PROOF_CMD     test hook: command run once per patch (no grouping) in the worktree with the
#                    function name as its first argument and the module name as its second; exit 0:
#                    the proof accepted the bug; exit 1: it rejected it; any other exit: the check
#                    could not run. Default: Verus on each group, with VERUS_PACKAGES,
#                    VERUS_TARGET_DIR, VERUS_BIN_DIR, and VERUS_RUST_TOOLCHAIN from the justfile
#      VERUS_PACKAGES crates the Verus call checks, space-separated (the justfile passes
#                    verus_packages); required unless PROOF_CMD or VERUS_CMD is set
#      VERUS_CMD     test hook for the grouped path: command run in the worktree instead of
#                    `cargo verus`; its output is read as Verus output
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"

planted_dir=${PLANTED_DIR:-proofs/planted}
scratch=$root/target/planted/run-$$

# Verus on the crates of VERUS_PACKAGES; prints the output. Exit 0 if Verus ran to a result.
# shellcheck disable=SC2329  # Invoked through check_group.
verus_run() {
    local output package packages=()
    if [[ -n ${VERUS_CMD:-} ]]; then
        output=$("$VERUS_CMD" 2>&1) || true
        printf '%s\n' "$output"
        grep -qE 'verification results:: [0-9]+ verified, [0-9]+ errors' <<<"$output"
        return
    fi
    : "${VERUS_TARGET_DIR:?VERUS_TARGET_DIR is not set (the justfile passes verus_target_dir)}"
    : "${VERUS_BIN_DIR:?VERUS_BIN_DIR is not set (the justfile passes the Verus install folder)}"
    : "${VERUS_RUST_TOOLCHAIN:?VERUS_RUST_TOOLCHAIN is not set (the justfile passes the pin)}"
    for package in $VERUS_PACKAGES; do packages+=(-p "$package"); done
    # One build directory per job: parallel cargo runs would wait on one shared lock.
    output=$(PATH="$VERUS_BIN_DIR:$PATH" RUSTUP_TOOLCHAIN=$VERUS_RUST_TOOLCHAIN \
        RUSTFLAGS=--cap-lints=warn \
        CARGO_TARGET_DIR=$root/$VERUS_TARGET_DIR/planted-${PLANTED_SLOT:-0} CARGO_TERM_COLOR=never \
        cargo verus focus -F verus "${packages[@]}" 2>&1) || true
    printf '%s\n' "$output"
    grep -qE 'verification results:: [0-9]+ verified, [0-9]+ errors' <<<"$output"
}

# Prints "<file>:<line>:<message>" for the primary location of every Verus error in stdin. Color
# codes are removed first: CI sets CARGO_TERM_COLOR=always (run 47591153935).
error_locations() {
    sed -E $'s/\x1b\\[[0-9;]*m//g' |
    awk '
        /^error/ { message = $0; pending = 1; next }
        pending && /^ *--> / {
            location = $2; sub(/:[0-9]+$/, "", location)
            print location ":" message; pending = 0
        }'
}

# Prints "<first> <last>" line numbers of function `Type::name` or `name` in <file> (its doc comment
# and attributes through its closing brace), or nothing if it is not found. Methods sit at one
# indentation level; the range starts at the first doc comment or attribute line above the `fn`
# line, so a method that follows the previous one without a blank line stays out of the range. A
# name without `::` is a top-level function: no indentation, closing brace `}` at the line start.
function_range() { # <file> <Type::name | name>
    if [[ $2 != *::* ]]; then
        awk -v name="$2" '
            { lines[NR] = $0 }
            END {
                for (i = 1; i <= NR; i++) {
                    if (lines[i] ~ ("^(pub )?(const )?fn " name "[(<]")) {
                        first = i
                        while (first > 1 && lines[first - 1] ~ /^(\/\/\/|#\[|\)\]$|  )/) first--
                        last = i
                        while (last < NR && lines[last] != "}") last++
                        print first, last
                        exit
                    }
                }
            }' "$1"
        return
    fi
    local file=$1 type=${2%%::*} name=${2##*::}
    awk -v type="$type" -v name="$name" '
        { lines[NR] = $0 }
        END {
            seen = 0
            for (i = 1; i <= NR; i++) {
                if (lines[i] ~ ("^impl " type "( |<)")) seen = 1
                if (seen && lines[i] ~ ("^    (pub )?(const )?fn " name "[(<]")) {
                    first = i
                    while (first > 1 && lines[first - 1] ~ /^    (\/\/\/|#\[|\)\]$|  )/) first--
                    last = i
                    while (last < NR && lines[last] != "    }") last++
                    print first, last
                    exit
                }
            }
        }' "$file"
}

# All patches of one group in one worktree, one Verus call; writes result-<index> for each.
check_group() { # <slot> <index>...
    local slot=$1 worktree index patch name function file range first last hit rule patch_abs tail_line applied=() failed=0
    shift
    worktree=$root/target/planted/wt-$$-$slot
    for index in "$@"; do
        patch=${patches[$index]}
        name=${patch##*/}
        patch_abs=$(realpath "$patch")
        if ! git -C "$worktree" apply "$patch_abs" 2>/dev/null; then
            echo "planted $name: does not apply — update the patch" > "$scratch/result-$index"
            failed=1
        else
            applied+=("$index")
        fi
    done
    if [[ ${#applied[@]} -gt 0 ]]; then
        local output status=0 errors
        output=$(cd "$worktree" && PLANTED_SLOT=$slot verus_run) || status=$?
        errors=$(error_locations <<<"$output")
        for index in "${applied[@]}"; do
            patch=${patches[$index]}
            name=${patch##*/}
            function=$(patch_function "$patch")
            rule=$(patch_rule "$patch")
            file=$(sed -n 's|^+++ b/||p' "$patch" | head -n 1)
            range=$(function_range "$worktree/$file" "$function")
            if [[ $status -ne 0 || -z "$range" ]]; then
                tail_line=${output##*$'\n'}
                echo "planted $name: the check did not run for $function: $tail_line" > "$scratch/result-$index"
                failed=1
                continue
            fi
            read -r first last <<<"$range"
            hit=$(awk -F: -v file="$file" -v first="$first" -v last="$last" \
                '$1 == file && $2 >= first && $2 <= last { sub(/^[^:]*:[^:]*:/, ""); print; exit }' <<<"$errors")
            if [[ -n "$hit" ]]; then
                echo "planted $name: rejected (${hit#error: })" > "$scratch/result-$index"
            else
                echo "planted $name: ACCEPTED — the check of $rule ($function) no longer rejects this bug" > "$scratch/result-$index"
                failed=1
            fi
        done
        for ((i = ${#applied[@]} - 1; i >= 0; i--)); do
            patch_abs=$(realpath "${patches[${applied[$i]}]}")
            git -C "$worktree" apply -R "$patch_abs"
        done
    fi
    return $failed
}

patch_rule() { # <patch>
    local rest
    rest=$(head -n 1 "$1")
    rest=${rest#\# }
    echo "${rest%% · *}"
}

patch_function() { # <patch>
    local rest
    rest=$(head -n 1 "$1")
    rest=${rest#\# }
    rest=${rest#* · }
    echo "${rest%% · *}"
}

# shellcheck disable=SC2329  # Invoked through the EXIT trap.
cleanup() {
    local dir
    for dir in "$root/target/planted/wt-$$-"*; do
        [[ -d "$dir" ]] || continue
        git worktree remove --force "$dir" 2>/dev/null || true
        rm -rf "$dir"
    done
    rm -rf "$scratch"
    rmdir "$root/target/planted" 2>/dev/null || true
    git worktree prune
}
trap cleanup EXIT

shopt -s nullglob
patches=("$planted_dir"/*.patch)
if [[ ${#patches[@]} -eq 0 ]]; then
    echo "check-planted-bugs: no patches in $planted_dir; nothing to re-check"
    exit 0
fi

if [[ -z ${PROOF_CMD:-} && -z ${VERUS_CMD:-} ]]; then
    : "${VERUS_PACKAGES:?VERUS_PACKAGES is not set (the justfile passes verus_packages)}"
fi

mkdir -p "$scratch"

# Units of work: with PROOF_CMD one patch each; else patches of one crate that target different
# functions share a unit (the first unit of that crate with no patch of the same function). Crates
# never share a unit: a Verus error in one crate stops Cargo before it checks the crates that depend
# on it, so their patches would read as ACCEPTED (005 tasks T022).
units=()
bad=0
if [[ -n ${PROOF_CMD:-} ]]; then
    for ((index = 0; index < ${#patches[@]}; index++)); do units+=("$index"); done
else
    declare -A taken=() unit_of=()
    for ((index = 0; index < ${#patches[@]}; index++)); do
        header=$(head -n 1 "${patches[$index]}")
        if [[ "$header" != "# "*" · "*" · "* ]]; then
            echo "planted ${patches[$index]##*/}: no header; the first line must read '# <rule> · <function> · <requirement>: <bug>'" > "$scratch/result-$index"
            bad=1
            continue
        fi
        function=$(patch_function "${patches[$index]}")
        crate=$(sed -n 's|^+++ b/crates/\([a-z_-]*\)/.*|\1|p' "${patches[$index]}" | head -n 1)
        for ((round = 0; ; round++)); do
            [[ -z ${taken["$crate $round $function"]:-} ]] && break
        done
        taken["$crate $round $function"]=1
        key="$crate $round"
        if [[ -z ${unit_of[$key]:-} ]]; then
            unit_of[$key]=${#units[@]}
            units+=("")
        fi
        unit=${unit_of[$key]}
        units[unit]="${units[unit]} $index"
    done
fi
jobs=${PLANTED_JOBS:-$(nproc)}
[[ $jobs -le ${#units[@]} ]] || jobs=${#units[@]}

# Worktrees of HEAD, plus the working tree's uncommitted changes (a clean CI checkout adds none).
changed=$scratch/changed.list
git ls-files -z --modified --others --exclude-standard > "$changed"
deleted=$scratch/deleted.list
git ls-files -z --deleted > "$deleted"
for ((slot = 0; slot < jobs; slot++)); do
    worktree=$root/target/planted/wt-$$-$slot
    git worktree add --detach --quiet "$worktree" HEAD
    while IFS= read -r -d '' file; do
        [[ -e "$file" ]] || continue # a deleted file is removed below
        mkdir -p "$(dirname "$worktree/$file")"
        cp -a "$file" "$worktree/$file"
    done < "$changed"
    while IFS= read -r -d '' file; do
        rm -f "$worktree/$file"
    done < "$deleted"
done

# One patch in one worktree; writes its result line to $scratch/result-<index> and exits non-zero
# if the gate must fail.
check_patch() { # <slot> <index> <patch>
    local slot=$1 index=$2 patch=$3 worktree name patch_abs header rest rule function module cmd status
    worktree=$root/target/planted/wt-$$-$slot
    name=${patch##*/}
    patch_abs=$(realpath "$patch")
    header=$(head -n 1 "$patch")
    rest=${header#\# }
    rule=${rest%% · *}
    function=${rest#* · }
    function=${function%% · *}
    if [[ "$rest" != *" · "*" · "* || -z "$rule" || -z "$function" ]]; then
        echo "planted $name: no header; the first line must read '# <rule> · <function> · <requirement>: <bug>'" > "$scratch/result-$index"
        return 1
    fi
    if ! git -C "$worktree" apply "$patch_abs" 2>/dev/null; then
        echo "planted $name: does not apply — update the patch" > "$scratch/result-$index"
        return 1
    fi
    # The module is the file the patch changes (crates/<crate>/src/<module>.rs).
    module=$(sed -n 's|^+++ b/crates/[a-z_-]*/src/\([a-z_]*\)\.rs$|\1|p' "$patch" | head -n 1)
    # shellcheck disable=SC2206  # PROOF_CMD is a command line; word splitting is intended.
    cmd=(${PROOF_CMD})
    status=0
    (cd "$worktree" && PLANTED_SLOT=$slot "${cmd[@]}" "$function" "$module" > "$scratch/output-$index" 2>&1) || status=$?
    git -C "$worktree" apply -R "$patch_abs"
    case $status in
        0)
            echo "planted $name: ACCEPTED — the check of $rule ($function) no longer rejects this bug" > "$scratch/result-$index"
            return 1
            ;;
        1)
            reason=$(head -n 1 "$scratch/output-$index")
            echo "planted $name: rejected (${reason:-proof failed})" > "$scratch/result-$index"
            ;;
        *)
            tail=$(tail -n 3 "$scratch/output-$index" || true)
            echo "planted $name: the check did not run (exit $status): ${tail//$'\n'/ }" > "$scratch/result-$index"
            return 1
            ;;
    esac
}

# Each slot takes patches slot, slot + jobs, ...; slots run in parallel.
pids=()
for ((slot = 0; slot < jobs; slot++)); do
    (
        status=0
        for ((unit = slot; unit < ${#units[@]}; unit += jobs)); do
            if [[ -n ${PROOF_CMD:-} ]]; then
                check_patch "$slot" "$unit" "${patches[$unit]}" || status=1
            else
                # shellcheck disable=SC2086  # The unit is a list of patch indexes.
                check_group "$slot" ${units[$unit]} || status=1
            fi
        done
        exit $status
    ) &
    pids+=("$!")
done
fail=$bad
for pid in "${pids[@]}"; do
    wait "$pid" || fail=1
done
for ((index = 0; index < ${#patches[@]}; index++)); do
    cat "$scratch/result-$index"
done
exit $fail
