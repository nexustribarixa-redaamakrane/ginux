# Gate 100: Execute a native service on AArch64

## Goal

Run a real native service ELF at EL0 on AArch64 with a valid boot record and
prove, in QEMU, that it uses the host ABI gate and exits cleanly.

## Completed work

- [x] Built `ginux-graphics-service-runtime` for
      `aarch64-unknown-none-softfloat` and checked in the ELF as
      `tests/aarch64/userspace/graphics.elf` (189,008 bytes, links at
      `0x200000`).
- [x] `write_measured_tool_record` writes a typed boot record into a user
      root's tool image buffer and returns its user-visible virtual address.
- [x] The AArch64 boot loads `GRAPHICS.ELF` from the FAT ELF disk, creates a
      user root with `NativeGraphicsBootV0::new(1, COMPLETE, 1)` at
      `0x230000`, sets the console capability, enters EL0 with the record in
      `x19`, and reports the exit status.
- [x] The service's discovery, descriptor, console-write and exit host calls
      are all serviced by the existing AArch64 native gate.
- [x] The smoke harness stages `GRAPHICS.ELF` and asserts the service marker
      and a zero exit status.

## Evidence

- QEMU serial: `ginux: graphical controller service ready`,
  `ginux: aarch64 native graphics service exit=0`.
- Full AArch64 smoke (GICv2/GICv3).
- x86_64 kernel check: 0 errors (AArch64-only code paths).

## Remaining

- The graphics service is run in `COMPLETE` (lifecycle) mode only; the
  `VALIDATE_DEVICES` path (display/input/blit/windowing contracts) is not yet
  exercised on AArch64.
- Volume/network/protocol services still need their device/host-wait paths
  (notably native block-wait op 19 and packet ops) on AArch64.
