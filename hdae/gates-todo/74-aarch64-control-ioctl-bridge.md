# Gate 74: AArch64 Linux-ABI control ioctl bridge

## Goal

Let a Linux-ABI host process (the future init/controller) reach the native
control ABI through `ioctl(/dev/ginuxctl, GINUX_CONTROL_IOCTL, request)` on
AArch64, mirroring the x86_64 transport.

## Completed work

- [x] `SYS_ioctl` (29) dispatch in the AArch64 Linux gate for
  `GINUX_CONTROL_IOCTL` (`0xc0204701`).
- [x] Descriptor-to-capability mapping (1/2 console, 3 host-manage), request
  validation (`size`/`version`/`reserved`), and payload extraction
  (`operation`, `first`, `second`).
- [x] Operations bridged to the native implementations: discovery,
  descriptor, console write, `DOMAIN_CONTROL` (including the deferred
  `SPAWN_TOOL` suspend and `SPAWN_TOOL_QUERY`).
- [x] Checked-in Linux-ABI fixture `native-ioctl.elf`: calls fd 3 discovery
  and descriptor through the ioctl and validates v4 + 16-byte descriptor.

## Evidence

- QEMU serial: `a64-ioctl: discovery=4`,
  `a64-ioctl: descriptor=16 version=4`, `a64-ioctl: exit 0`,
  `ginux: aarch64 ioctl exit=0`.
- `tests/qemu/aarch64-smoke.sh`: GICv2 PASS and GICv3 PASS.
- `cargo check -p ginux-kernel --target x86_64-unknown-none`: pass.

## Remaining

- The real init/controller still needs the broader Linux syscall and domain
  surface before it can run as PID 1.
