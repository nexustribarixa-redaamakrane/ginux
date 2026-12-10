# Gate 71: AArch64 native tool ABI, base tools and init build

## Goal

Make the native host software (base tools + init/controller) buildable and
runnable on AArch64 instead of carrying x86-only `int 0x80` entry code.

## Completed work

- [x] Shared architecture layer `ginux_native_abi::arch`:
  - `call` (`int 0x80` on x86_64, `svc #0x80` on AArch64),
  - `exit` and `fail`,
  - `native_tool_entry!` macro emitting the per-arch `_start`
    (`rbx` boot record on x86_64, `x19` on AArch64).
- [x] `services/base-echo` ported by hand to the shared layer.
- [x] The other eight base tools (`cat`, `clear`, `login`, `ls`, `proc`, `ps`,
  `shell`, `uname`) ported mechanically to the shared layer.
- [x] All nine base tools build for `aarch64-unknown-none-softfloat` and
  `x86_64-unknown-none`.
- [x] `control-plane/runtime` (init) gains AArch64 `_start`, `linux_syscall`
  and `linux_syscall6` (`svc #0`, `x8` number, `x0..x5` arguments). It builds
  cleanly for both targets.
- [x] Real tool run: `base-echo` linked at the bring-up user address is read
  from the FAT disk and executed at EL0 through the AArch64 native gate; it
  prints its boot text and exits 0 (`native-echo: native hello`,
  `native exit=0`).

## Evidence

- `cargo build --target aarch64-unknown-none-softfloat` for all nine base
  tool packages: pass.
- `cargo build --target x86_64-unknown-none` for the same packages: pass.
- `cargo build --package ginux-controller-runtime` for both targets: pass,
  no warnings.
- QEMU GICv3 run: base-echo output and clean exit through `svc #0x80`.

## Remaining

- Embedding the AArch64 payloads in the measured initramfs requires the
  manifest build, which also builds the four native services
  (volume/network/protocol/graphics); those are out of this port's scope and
  still x86-only.
- Running init needs the managed controller loop (Gate 68) on top of the
  domain/address-space port.
