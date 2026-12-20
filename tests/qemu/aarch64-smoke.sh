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

check_log() {
  local log="$1"
  local gicver="$2"
  grep -q "ginux: aarch64 kernel entered" "$log"
  grep -q "ginux: ucs-x UTF-∞-8 codec active" "$log"
  grep -q "ginux: aarch64 MMU/paging initialized" "$log"
  grep -q "ginux: aarch64 GIC initialized version=$gicver" "$log"
  if [ "$gicver" = "3" ]; then
    grep -q "ginux: aarch64 ITS LPI OK" "$log"
    grep -q "ginux: aarch64 MSI-X LPI OK" "$log"
  fi
  grep -q "ginux: aarch64 timer IRQ observed" "$log"
  grep -q "ginux: aarch64 W^X page-table OK" "$log"
  grep -q "ginux: aarch64 PCI virtio functions=" "$log"
  grep -q "ginux: aarch64 W^X write fault OK" "$log"
  grep -q "ginux: aarch64 stack guard pages OK" "$log"
  grep -q "ginux: aarch64 virtio-mmio slot=" "$log"
  grep -q "ginux: aarch64 virtio-mmio devices=" "$log"
  grep -q "ginux: aarch64 virtio-rng OK" "$log"
  grep -q "ginux: aarch64 virtio-blk status=0" "$log"
  grep -q "ginux: aarch64 virtio-net ARP OK" "$log"
  grep -q "ginux: aarch64 virtio-net ICMP OK" "$log"
  grep -q "ginux: aarch64 virtio-net DHCP OK" "$log"
  grep -q "ginux: aarch64 virtio-net TCP OK" "$log"
  grep -q "ginux: aarch64 SMP online=2" "$log"
  grep -q "AArch64 SVC OK" "$log"
  grep -q "ginux: aarch64 userspace SVC test exit=0" "$log"
  grep -q "ginux: aarch64 FAT type=" "$log"
  grep -q "ginux: aarch64 FAT transport=pci" "$log"
  grep -q "ginux: aarch64 FAT transport=mmio" "$log"
  grep -q "ginux: aarch64 elf64 disk bytes=" "$log"
  grep -q "a64-user: start argc=0x2" "$log"
  grep -q "a64-user: argv1=arg1" "$log"
  grep -q "a64-user: env0=GINUX=1" "$log"
  grep -q "a64-user: brk OK base=0x71000000" "$log"
  grep -q "a64-user: mmap OK at=0x73000000" "$log"
  grep -q "a64-user: exit 0" "$log"
  grep -q "ginux: aarch64 elf64 exit=0" "$log"
  grep -q "a64-abi: file HELLO FROM FAT" "$log"
  grep -q "a64-abi: lseek+readv OK" "$log"
  grep -q "a64-abi: writev OK" "$log"
  grep -q "a64-abi: pread64 OK" "$log"
  grep -q "a64-abi: pwrite OK" "$log"
  grep -q "a64-abi: uname Ginux" "$log"
  grep -q "a64-abi: clock OK" "$log"
  grep -q "a64-abi: sleep OK" "$log"
  grep -q "a64-abi: random OK" "$log"
  grep -q "ginux: aarch64 abi exit=0" "$log"
  grep -q "ginux: graphical controller service ready" "$log"
  grep -q "ginux: aarch64 native graphics service exit=0" "$log"
  grep -q "native-echo: native hello" "$log"
  grep -q "ginux: aarch64 native exit=0" "$log"
  grep -q "child spawned" "$log"
  grep -q "a64-spawn: outcome=1" "$log"
  grep -q "ginux: aarch64 memory map initialized" "$log"
  grep -q "ginux: aarch64 measured root verified=1 published=1" "$log"
  grep -q "ginux: aarch64 spawn demo OK" "$log"
  grep -q "a64-ioctl: discovery=4" "$log"
  grep -q "a64-ioctl: descriptor=16 version=4" "$log"
  grep -q "a64-ioctl: proc result=40 pid=1 ppid=0" "$log"
  grep -q "ginux: aarch64 ioctl exit=0" "$log"
  grep -q "ginux: aarch64 spawn slots OK" "$log"
  grep -q "ginux: aarch64 user root isolation OK" "$log"
  grep -q "ginux: aarch64 preempt switch OK" "$log"
  grep -q "a64-preempt: thread 0 done .*saw_other=1" "$log"
  grep -q "a64-preempt: thread 1 done .*saw_other=1" "$log"
  grep -q "ginux: aarch64 user preempt OK" "$log"
  grep -q "ginux: aarch64 smp sched OK" "$log"
  grep -q "ginux: aarch64 blocking switch OK" "$log"
  grep -q "ginux: aarch64 priority weights OK" "$log"
  grep -q "ginux: aarch64 bring-up reached idle loop" "$log"
  grep -q "a64-power: requesting shutdown" "$log"
  if grep -q "a64-power: shutdown returned" "$log"; then
    echo "aarch64 smoke gicv${gicver}: host shutdown returned" >&2
    return 1
  fi
}

DISK="$BUILD_DIR/test-disk.img"
python -c "open('$DISK','wb').write(bytes(1024*1024))" 2>/dev/null || true

# The kernel loads this binary from a FAT volume at runtime (no embedding).
# A separate directory keeps UEFI from treating the disk as a boot device.
ELF_DIR="$BUILD_DIR/elf-dir"
rm -rf "$ELF_DIR"
mkdir -p "$ELF_DIR"
# TEST.ELF lives on the ESP read over PCI; PREEMPT.ELF on the mmio disk.
cp "$ROOT/tests/aarch64/userspace/hello.elf" "$ESP_DIR/TEST.ELF"
cp "$ROOT/tests/aarch64/userspace/preempt.elf" "$ELF_DIR/PREEMPT.ELF"
cp "$ROOT/tests/aarch64/userspace/abi.elf" "$ELF_DIR/ABI.ELF"
cp "$ROOT/tests/aarch64/userspace/native-echo.elf" "$ELF_DIR/NATIVE.ELF"
cp "$ROOT/tests/aarch64/userspace/native-spawn.elf" "$ELF_DIR/SPAWN.ELF"
cp "$ROOT/tests/aarch64/userspace/native-ioctl.elf" "$ELF_DIR/IOCTL.ELF"
cp "$ROOT/tests/aarch64/userspace/native-power.elf" "$ELF_DIR/POWER.ELF"
cp "$ROOT/tests/aarch64/userspace/echo.elf" "$ELF_DIR/ECHO.ELF"
cp "$ROOT/tests/aarch64/userspace/graphics.elf" "$ELF_DIR/GRAPHICS.ELF"
printf 'HELLO FROM FAT\r\n' > "$ELF_DIR/HELLO.TXT"

run_case() {
  local gicver="$1"
  local log="$BUILD_DIR/smoke-gicv${gicver}.log"
  : > "$log"
  # TCP echo server on the host loopback; QEMU maps the guest gateway
  # (10.0.2.2) to host loopback for outbound connections.
  python "$ROOT/tests/aarch64/tcp-echo-server.py" 12345 >/dev/null 2>&1 &
  local tcp_server=$!
  run_qemu \
    -machine virt,gic-version="$gicver" \
    -cpu cortex-a57 \
    -smp 2 \
    -m 2G \
    -accel tcg \
    -nographic \
    -serial file:"$log" \
    -drive if=pflash,format=raw,readonly=on,file="$AAVMF_CODE" \
    -drive if=pflash,format=raw,file="$VARS" \
    -drive if=virtio,format=raw,file=fat:rw:"$ESP_DIR" \
    -drive if=none,id=elfdisk,format=raw,file=fat:rw:"$ELF_DIR" \
    -device virtio-blk-device,drive=elfdisk \
    -global virtio-mmio.force-legacy=false \
    -drive if=none,id=hd0,file="$DISK",format=raw \
    -device virtio-blk-device,drive=hd0 \
    -device virtio-rng-device \
    -netdev user,id=net0 -device virtio-net-device,netdev=net0 \
    >/dev/null 2>&1 || true
  kill -9 "$tcp_server" 2>/dev/null || true
  wait "$tcp_server" 2>/dev/null || true
  check_log "$log" "$gicver"
  echo "aarch64 smoke gicv${gicver}: PASS"
}

run_case 2
run_case 3
echo "aarch64 smoke: PASS"
