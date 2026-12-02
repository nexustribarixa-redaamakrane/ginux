#!/usr/bin/env bash

set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"

llvm_bin=${LLVM_BIN:-/usr/lib/llvm-18/bin}
target_dir=${STACK_TRACE_TARGET_DIR:-build/stack-trace-target}
release_dir="$target_dir/x86_64-unknown-uefi/release"
max_attempts=${STACK_TRACE_ATTEMPTS:-4}

feature_args=()
if [[ -n "${STACK_TRACE_FEATURES:-}" ]]; then
    feature_args=(--features "$STACK_TRACE_FEATURES")
fi

build() {
    # Build with the exact canonical release profile. The kernel and boot crates
    # keep debug info, which also makes the linker emit a PDB alongside the
    # stripped release image that the generator reads.
    CARGO_TARGET_DIR="$target_dir" \
        cargo build --package ginux-boot --target x86_64-unknown-uefi --release \
        ${feature_args[@]+"${feature_args[@]}"}
}

text_hash() {
    local efi=$1
    local scratch
    scratch=$(mktemp "${TMPDIR:-/tmp}/ginux-text.XXXXXX")
    "$llvm_bin/llvm-objcopy" --dump-section ".text=$scratch" "$efi"
    sha256sum "$scratch" | awk '{ print $1 }'
    rm -f "$scratch"
}

select_pdb() {
    local efi=$1
    local referenced
    local candidate
    referenced=$("$llvm_bin/llvm-readobj" --coff-debug-directory "$efi" 2>/dev/null |
        sed -n 's/^[[:space:]]*PDBFileName:[[:space:]]*//p' | head -n 1)
    for candidate in \
        "$release_dir/$referenced" \
        "$release_dir/ginux_boot.pdb" \
        "$release_dir"/*.pdb; do
        [[ -f "$candidate" ]] || continue
        if python3 tools/stack-trace/generate_stack_symbols.py \
            --verify-pdb --llvm-bin "$llvm_bin" --efi "$efi" --pdb "$candidate" \
            >/dev/null 2>&1; then
            printf '%s\n' "$candidate"
            return 0
        fi
    done
    return 1
}

build

attempt=1
while :; do
    efi="$release_dir/ginux-boot.efi"
    [[ -f "$efi" ]] || {
        printf 'stack symbols: missing %s\n' "$efi" >&2
        exit 1
    }
    pdb=$(select_pdb "$efi") || {
        printf 'stack symbols: no PDB matches %s; debug info is unavailable\n' "$efi" >&2
        exit 1
    }

    before=$(text_hash "$efi")

    python3 tools/stack-trace/generate_stack_symbols.py \
        --llvm-bin "$llvm_bin" \
        --pdb "$pdb" \
        --efi "$efi" \
        --output kernel/src/stack_symbols.rs \
        --repo-root "$root"

    # The tables change the size of the data sections, which shifts the
    # RIP-relative immediates inside .text and can change code generation on the
    # bootstrap build. Rebuild with the new tables and repeat until the image
    # stops moving; the final tables then describe the final .text exactly.
    build

    after=$(text_hash "$efi")
    if [[ "$before" == "$after" ]]; then
        break
    fi
    if (( attempt >= max_attempts )); then
        printf 'stack symbols: .text did not converge after %d attempts\n' "$attempt" >&2
        printf '  before %s\n  after  %s\n' "$before" "$after" >&2
        exit 1
    fi
    printf 'stack symbols: .text moved, regenerating from the rebuilt image (attempt %d)\n' "$attempt"
    attempt=$((attempt + 1))
done

python3 tools/stack-trace/generate_stack_symbols.py \
    --llvm-bin "$llvm_bin" \
    --check \
    --efi "$efi" \
    --table kernel/src/stack_symbols.rs
