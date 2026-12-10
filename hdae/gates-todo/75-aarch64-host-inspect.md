# Gate 75: AArch64 host-inspect domain surface

## Goal

Provide the host inspection surface used by `ps`/`proc` on AArch64: the init
process at PID 1 with PPID 0, observable through the native ABI and the
`/dev/ginuxctl` ioctl bridge.

## Completed work

- [x] Native operation 32 (`HOST_INSPECT`) implemented in the AArch64 gate:
  validates the request (`size`, `version`, output buffer), the host-manage
  capability, and serves `PROC_ENUMERATE` / `PROC_STATUS`.
- [x] The host currently has exactly one process: `kind=CONTROLLER`,
  `state=READY`, `active_threads=1`, `pid=1`, `parent_pid=0`, with a
  `next_cursor` that terminates the enumeration after one record.
- [x] Exposed through `ioctl(GINUX_CONTROL_IOCTL)` as well as `svc #0x80`.
- [x] Checked-in fixture `native-ioctl.elf` extended to enumerate the process
  list and validate the record.

## Evidence

- QEMU serial: `a64-ioctl: proc result=40 pid=1 ppid=0 next=1`,
  `a64-ioctl: exit 0`, `ginux: aarch64 ioctl exit=0`.
- Full `aarch64-smoke.sh` run (GICv2/GICv3) with the new assertion.
- `cargo check -p ginux-kernel --target x86_64-unknown-none`: pass.

## Remaining

- Records for spawned domains/tools once the controller runs; the surface
  currently reports only init.
