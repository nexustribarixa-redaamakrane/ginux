# Gate 73: AArch64 managed spawn loop

## Goal

Complete the deferred `NATIVE_DOMAIN_SPAWN_TOOL` path on AArch64: a parent
tool suspends in the trap, a kernel managed loop runs the child at EL0,
completes the request, and resumes the parent, which reads the outcome with
`NATIVE_DOMAIN_SPAWN_TOOL_QUERY`.

## Completed work

- [x] EL0-aware context save/restore in the AArch64 run queue: `SP_EL0` is
  saved and restored with the exception frame (`user_sp` per thread).
- [x] `aarch64_start_spawn_demo`: thread 0 hosts the parent EL0 tool, thread 2
  is the kernel managed-loop thread.
- [x] Native gate operation 33 (`DOMAIN_CONTROL`):
  - `SPAWN_TOOL` (17): MANAGE-capability check, copies
    `NativeSpawnToolRequestV0`, validates size/version/reserved, bounds the
    path (<=255) and text (<=128), stages the spawn slots, and blocks the
    caller with token `SPAW`.
  - `SPAWN_TOOL_QUERY` (18): returns the completed/failed result.
- [x] Managed loop (`spawn_loop_entry`) takes the request, resolves
  `native/base-echo` to `ECHO.ELF`, loads it at EL0, runs it with
  `NativeToolBootV0`, completes the spawn, wakes the parent, and exits.
- [x] The nested EL0 run preserves the parent's EL0 return continuation
  (`test_return_state`/`restore_test_return`).
- [x] Checked-in parent fixture (`native-spawn.rs`, linked at 0x68000000 so
  it survives the child load at 0x70000000) and `echo.elf` child.

## Evidence

- QEMU serial: `child spawned`, `a64-spawn: outcome=1`,
  `ginux: aarch64 spawn parent exit=0`, `ginux: aarch64 spawn demo OK`.
- `tests/qemu/aarch64-smoke.sh`: GICv2 PASS and GICv3 PASS.

## Limitations

- The measured-root lookup is a bring-up mapping: `native/base-echo` resolves
  to the checked-in `ECHO.ELF` on the FAT disk, not the embedded CPIO root.
- One spawn level is proven; a child that itself spawns (nested depth) is not
  exercised yet.
- The real init/controller is not the parent yet; it still needs the full
  Linux-ABI + domain surface.
