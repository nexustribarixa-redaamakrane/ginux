# Gate 76: AArch64 host power control

## Goal

Implement the host shutdown/reboot domain-control operations on AArch64 and
prove shutdown end-to-end with a clean QEMU exit.

## Completed work

- [x] `DOMAIN_HOST_SHUTDOWN` (4) and `DOMAIN_HOST_REBOOT` (16) in the native
  domain-control dispatch, gated by the host-manage capability, mapping to
  PSCI `SYSTEM_OFF`/`SYSTEM_RESET`.
- [x] Checked-in Linux-ABI fixture `native-power.elf` requests shutdown
  through `/dev/ginuxctl`; the trailing "shutdown returned" line would only
  print if the operation were rejected.
- [x] The bring-up image runs the power fixture as its final EL0 tool after
  the idle marker.

## Evidence

- QEMU serial: `ginux: aarch64 bring-up reached idle loop`,
  `a64-power: requesting shutdown`, then QEMU exits (no
  `a64-power: shutdown returned`).
- `tests/qemu/aarch64-smoke.sh` asserts the request and the absence of a
  return, and the full GICv2/GICv3 run passes.

## Remaining

- Reboot shares the PSCI path but is not exercised by the smoke (it would
  restart the machine).
