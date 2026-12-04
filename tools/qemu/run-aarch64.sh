#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ESP_DIR="$ROOT/build/esp"
QEMU="${QEMU_AARCH64:-qemu-system-aarch64}"
if ! command -v "$QEMU" >/dev/null 2>&1 && [[ -x "/c/Program Files/qemu/qemu-system-aarch64.exe" ]]; then
  QEMU="/c/Program Files/qemu/qemu-system-aarch64.exe"
fi
AAVMF_CODE="${AAVMF_CODE:-}"
AAVMF_VARS_SRC="${AAVMF_VARS_SRC:-}"
for c in "$AAVMF_CODE" /usr/share/AAVMF/AAVMF_CODE.fd /usr/share/edk2/aarch64/QEMU_EFI.fd "/c/Program Files/qemu/share/edk2-aarch64-code.fd"; do
  [[ -n "$c" && -f "$c" ]] && AAVMF_CODE="$c" && break
done
for v in "$AAVMF_VARS_SRC" /usr/share/AAVMF/AAVMF_VARS.fd /usr/share/edk2/aarch64/QEMU_VARS.fd "/c/Program Files/qemu/share/edk2-arm-vars.fd"; do
  [[ -n "$v" && -f "$v" ]] && AAVMF_VARS_SRC="$v" && break
done
BUILD_DIR="$ROOT/build/qemu-aarch64"
VARS="$BUILD_DIR/AAVMF_VARS.fd"

mkdir -p "$BUILD_DIR"
if [[ ! -f "$VARS" ]]; then
  if [[ -n "$AAVMF_VARS_SRC" && -f "$AAVMF_VARS_SRC" ]]; then
    cp "$AAVMF_VARS_SRC" "$VARS"
  else
    dd if=/dev/zero of="$VARS" bs=1M count=64 >/dev/null 2>&1 || python -c "open(r'$VARS','wb').write(b'\0'*67108864)"
  fi
fi

ACCEL="${QEMU_ACCEL:-tcg}"
if [[ "$ACCEL" == "kvm" ]]; then
  ACCEL_ARG="-accel kvm"
else
  ACCEL_ARG="-accel tcg"
fi

GIC_VERSION="${QEMU_GIC_VERSION:-2}"
exec "$QEMU" \
  -machine virt,gic-version="$GIC_VERSION" \
  -cpu cortex-a57 \
  -smp "${QEMU_SMP:-2}" \
  -m "${QEMU_MEMORY:-2G}" \
  $ACCEL_ARG \
  -nographic \
  -serial mon:stdio \
  -drive if=pflash,format=raw,readonly=on,file="$AAVMF_CODE" \
  -drive if=pflash,format=raw,file="$VARS" \
  -drive if=virtio,format=raw,file=fat:rw:"$ESP_DIR" \
    -global virtio-mmio.force-legacy=false \
    -device virtio-rng-device \
  -device virtio-blk-device,drive=drive0 \
  -netdev user,id=net0 -device virtio-net-device,netdev=net0
