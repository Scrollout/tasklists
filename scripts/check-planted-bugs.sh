#!/usr/bin/env bash
# Planted-bug re-check (constitution XI, spec FR-008, FR-017, FR-019): every patch in PLANTED_DIR
# is applied in a temporary worktree, and the proof check MUST reject it.
#
# Patch header (first line): `# <rule id> · <function> · <requirement>: <what the bug does>`.
# The proof check runs on that function only (`--verify-function`; research R6). `cargo verus`
# re-checks `vstd` on every call (about 20 s), so patches run in parallel worktrees, one per job.
# Env: PLANTED_DIR   patch folder (default: proofs/planted)
#      PLANTED_JOBS  parallel jobs (default: number of CPUs, at most the number of patches)
#      PROOF_CMD     command run in the worktree with the function name as its first argument and
#                    the module name as its second; exit 0: the proof accepted the bug; exit 1: it
#                    rejected it; any other exit: the check could not run (default: Verus on that
#                    function, with VERUS_TARGET_DIR, VERUS_BIN_DIR, and VERUS_RUST_TOOLCHAIN
#                    from the justfile)
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"

planted_dir=${PLANTED_DIR:-proofs/planted}
scratch=$root/target/planted/run-$$

# Verus on one function. Exit 0: accepted (0 errors); 1: rejected (errors found); 2: not run.
# shellcheck disable=SC2329  # Invoked through the `cmd` array below.
default_proof() {
    local function=$1 module=$2 output reason
    : "${VERUS_TARGET_DIR:?VERUS_TARGET_DIR is not set (the justfile passes verus_target_dir)}"
    : "${VERUS_BIN_DIR:?VERUS_BIN_DIR is not set (the justfile passes the Verus install folder)}"
    : "${VERUS_RUST_TOOLCHAIN:?VERUS_RUST_TOOLCHAIN is not set (the justfile passes the pin)}"
    # One build directory per job: parallel cargo runs would wait on one shared lock.
    output=$(PATH="$VERUS_BIN_DIR:$PATH" RUSTUP_TOOLCHAIN=$VERUS_RUST_TOOLCHAIN \
        RUSTFLAGS=--cap-lints=warn \
        CARGO_TARGET_DIR=$root/$VERUS_TARGET_DIR/planted-${PLANTED_SLOT:-0} \
        cargo verus focus -F verus -p domain -- \
        --verify-only-module "$module" --verify-function "$function" 2>&1) || true
    if grep -qE 'verification results:: [0-9]+ verified, 0 errors' <<<"$output"; then
        return 0
    fi
    if grep -qE 'verification results:: [0-9]+ verified, [1-9][0-9]* errors' <<<"$output"; then
        reason=$(grep -m1 -oE 'postcondition not satisfied|precondition not satisfied|assertion failed|possible arithmetic underflow/overflow' <<<"$output" || true)
        echo "${reason:-proof failed}"
        return 1
    fi
    echo "check-planted-bugs: the proof check did not run for $function:" >&2
    tail -n 5 <<<"$output" >&2
    return 2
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

jobs=${PLANTED_JOBS:-$(nproc)}
[[ $jobs -le ${#patches[@]} ]] || jobs=${#patches[@]}
mkdir -p "$scratch"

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
    # The module is the file the patch changes (crates/domain/src/<module>.rs).
    module=$(sed -n 's|^+++ b/crates/domain/src/\([a-z_]*\)\.rs$|\1|p' "$patch" | head -n 1)
    # shellcheck disable=SC2206  # PROOF_CMD is a command line; word splitting is intended.
    cmd=(${PROOF_CMD:-default_proof})
    status=0
    (cd "$worktree" && PLANTED_SLOT=$slot "${cmd[@]}" "$function" "$module" > "$scratch/output-$index" 2>&1) || status=$?
    git -C "$worktree" apply -R "$patch_abs"
    case $status in
        0)
            echo "planted $name: ACCEPTED — the proof of $rule ($function) no longer rejects this bug" > "$scratch/result-$index"
            return 1
            ;;
        1)
            reason=$(head -n 1 "$scratch/output-$index")
            echo "planted $name: rejected (${reason:-proof failed})" > "$scratch/result-$index"
            ;;
        *)
            tail=$(tail -n 3 "$scratch/output-$index" || true)
            echo "planted $name: the proof check did not run (exit $status): ${tail//$'\n'/ }" > "$scratch/result-$index"
            return 1
            ;;
    esac
}

# Each slot takes patches slot, slot + jobs, ...; slots run in parallel.
pids=()
for ((slot = 0; slot < jobs; slot++)); do
    (
        status=0
        for ((index = slot; index < ${#patches[@]}; index += jobs)); do
            check_patch "$slot" "$index" "${patches[$index]}" || status=1
        done
        exit $status
    ) &
    pids+=("$!")
done
fail=0
for pid in "${pids[@]}"; do
    wait "$pid" || fail=1
done
for ((index = 0; index < ${#patches[@]}; index++)); do
    cat "$scratch/result-$index"
done
exit $fail
