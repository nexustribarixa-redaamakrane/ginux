#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
ESP_DIR="$ROOT/build/esp"
QEMU="${QEMU_AARCH64:-qemu-system-aarch64}"
if ! command -v "$QEMU" >/dev/null 2>&1 && [ -x "/c/Program Files/qemu/qemu-system-aarch64.exe" ]; then
  QEMU="/c/Program Files/qemu/qemu-system-aarch64.exe"
fi
AAVMF_CODE="${AAVMF_CODE:-}"
AAVMF_VARS_SRC="${AAVMF_VARS_SRC:-}"
for c in "$AAVMF_CODE" /usr/share/AAVMF/AAVMF_CODE.fd /usr/share/edk2/aarch64/QEMU_EFI.fd "/c/Program Files/qemu/share/edk2-aarch64-code.fd"; do
  [ -n "$c" ] && [ -f "$c" ] && AAVMF_CODE="$c" && break
done
for v in "$AAVMF_VARS_SRC" /usr/share/AAVMF/AAVMF_VARS.fd /usr/share/edk2/aarch64/QEMU_VARS.fd "/c/Program Files/qemu/share/edk2-arm-vars.fd"; do
  [ -n "$v" ] && [ -f "$v" ] && AAVMF_VARS_SRC="$v" && break
done
BUILD_DIR="$ROOT/build/qemu-aarch64"
VARS="$BUILD_DIR/AAVMF_VARS.fd"
LOG="$BUILD_DIR/smoke.log"

mkdir -p "$BUILD_DIR"
if [ ! -f "$VARS" ]; then
  if [ -n "$AAVMF_VARS_SRC" ] && [ -f "$AAVMF_VARS_SRC" ]; then
    cp "$AAVMF_VARS_SRC" "$VARS"
  else
    dd if=/dev/zero of="$VARS" bs=1M count=64 >/dev/null 2>&1 || true
  fi
fi

TIMEOUT_SECS="${QEMU_TIMEOUT:-45}"
run_qemu() { "$QEMU" "$@"; }
if command -v timeout >/dev/null 2>&1; then
  run_qemu() { timeout "$TIMEOUT_SECS" "$QEMU" "$@"; }
elif command -v gtimeout >/dev/null 2>&1; then
  run_qemu() { gtimeout "$TIMEOUT_SECS" "$QEMU" "$@"; }
fi

run_qemu \
  -machine virt,gic-version=2 \
  -cpu cortex-a57 \
  -smp 2 \
  -m 2G \
  -accel tcg \
  -nographic \
  -serial file:"$LOG" \
  -drive if=pflash,format=raw,readonly=on,file="$AAVMF_CODE" \
  -drive if=pflash,format=raw,file="$VARS" \
  -drive if=virtio,format=raw,file=fat:rw:"$ESP_DIR" \
  >/dev/null 2>&1 || true

grep -q "ginux: aarch64 kernel entered" "$LOG"
grep -q "ginux: aarch64 MMU/paging initialized" "$LOG"
grep -q "ginux: aarch64 GIC initialized version=2" "$LOG"
grep -q "ginux: aarch64 timer IRQ observed" "$LOG"
grep -q "ginux: aarch64 bring-up reached idle loop" "$LOG"
echo "aarch64 smoke: PASS"
