#!/usr/bin/env bash

set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"

llvm_bin=${LLVM_BIN:-/usr/lib/llvm-18/bin}
efi=${1:-target/x86_64-unknown-uefi/release/ginux-boot.efi}

[[ -f "$efi" ]] || {
    printf 'stack symbols: %s is missing; run `make build` first\n' "$efi" >&2
    exit 1
}

python3 tools/stack-trace/generate_stack_symbols.py \
    --llvm-bin "$llvm_bin" \
    --check \
    --efi "$efi" \
    --table kernel/src/stack_symbols.rs
