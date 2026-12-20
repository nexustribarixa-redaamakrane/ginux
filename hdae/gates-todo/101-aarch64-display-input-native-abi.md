# Gate 101: AArch64 native display/input ABI ops for the graphics path

## Goal

Implement the AArch64 native display and input host ABI operations needed by
the graphics service's device-validation path, and prove them with real QEMU
EL0 evidence.

## Completed work

- [x] `NATIVE_DISPLAY_OPERATION` (AArch64 native gate) now handles
      `QUERY`, `MAP`, `RESET`, `WRITE_PIXEL`, `FILL_RECT`, and `BLIT` with a
      dedicated display capability and returns the request size for
      mutating/query calls (matching the x86 contract).
- [x] `NATIVE_INPUT_OPERATION` now handles `READ` (queued event delivery,
      returns event size / 0 when empty) and `RESET` with a dedicated input
      capability.
- [x] The native gate exposes `set_display_capability`,
      `set_input_capability`, `push_input_event`, and `reset_input_events`;
      reset clears the queues/capabilities.
- [x] Real EL0 evidence (QEMU GICv2 serial, `smoke-gicv2.log`): the graphics
      service (`GRAPHICS.ELF`, `NativeGraphicsBootV1::device_validation`)
      executed its `validate_devices()` sequence at EL0 — wrong-cap display
      rejected, display query/write_pixel/reset returned 40, wrong-cap input
      rejected, three input events (KEY, POINTER_MOTION, POINTER_BUTTON)
      delivered, input reset returned 0.
- [x] The graphics service COMPLETE-mode smoke remains green (service ready +
      exit=0) on GICv2 and GICv3; x86 kernel check and x86 UEFI boot build
      remain green.

## Evidence

- QEMU (GICv2, captured during the VALIDATE_DEVICES EL0 run): SVC trace shows
  display op 40 wrong-cap -> `NATIVE_CALL_FAILED`, cap 2 query/write/reset ->
  40; input op 41 wrong-cap -> `NATIVE_CALL_FAILED`, cap 3 reads -> 24/24/24,
  reset -> 0. The service printed `ginux: graphical controller service ready`
  before the validation sequence.
- Full AArch64 smoke (GICv2/GICv3): PASS with
  `ginux: graphical controller service ready` and
  `ginux: aarch64 native graphics service exit=0`.
- x86_64: `cargo check -p ginux-kernel --target x86_64-unknown-none` PASS;
  `cargo build -p ginux-boot --target x86_64-unknown-uefi` PASS.

## Remaining / follow-up

- The prebuilt graphics service crashes after `validate_devices()` during the
  contract-probe/render path in VALIDATE_DEVICES mode (EC=0 unknown exception,
  ELR in service text, SP corrupted) — needs debugging before the full
  VALIDATE_DEVICES smoke can be asserted end-to-end.
- A stable in-kernel or dedicated-probe smoke for the full VALIDATE_DEVICES
  device path would make this regression-proof without depending on the
  contract-probe tail.
- Volume/network/protocol services still need their device/host-wait paths
  (notably native block-wait op 19 and packet ops) on AArch64.
