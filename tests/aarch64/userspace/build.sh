#!/usr/bin/env bash
# Rebuilds the checked-in AArch64 user test binary (hello.elf).
#
# The binary is committed so the QEMU smoke test does not depend on a
# cross-compilation at test time. Run this from the repository root after
# editing hello.rs or hello.ld.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"
for program in hello preempt abi; do
  rustc --target aarch64-unknown-none-softfloat \
    --edition 2021 -O -C panic=abort -C relocation-model=static -C strip=symbols \
    -C link-arg=-Ttests/aarch64/userspace/hello.ld \
    -o "tests/aarch64/userspace/$program.elf" \
    "tests/aarch64/userspace/$program.rs"
done
