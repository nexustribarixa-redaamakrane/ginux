# Standalone native cat program

## Source

Delegated continuation (human directive 2026-12-08) after Gate 49.
ADR 0005 distro direction; first builtin migration through the spawn
ABI.

## Goal

`cat PATH` runs as a standalone native program
(`services/base-cat`, measured root `native/base-cat`) spawned by
init, streaming the file through the native root-read ABI. The
controller's `cat` builtin is removed.

## Design

- Boot record v1 (additive, same 160-byte size): `reserved` becomes
  `root_capability` (0 = none). `is_valid` updated: version 0 or 1
  accepted; root capability may be 0. `new()` keeps version 1 with
  root_capability 0 (echo unchanged); `new_with_root()` grants it.
- Kernel spawn gains an optional second grant: when the tool boot
  record carries a root capability, `spawn_native_tool` adds a
  ROOT-object READ grant (control-plane boot root index 4) as the
  auxiliary domain's second boot handle. Tools without the grant are
  unaffected (version-1 record with 0).
- `base-cat` program: reads path from boot text, streams via
  `NATIVE_ROOT_OPERATION`/`ROOT_READ` (64-byte reads), writes via
  console capability, exits COMPLETED; missing/error path prints
  `cat: no such file or directory` itself and exits REJECTED (the
  controller maps REJECTED detail to the same line? No — the program
  prints the line; controller only reports spawn transport failures
  as `cat: spawn failed`).
  Wait: kernel spawn success requires COMPLETED detail. So base-cat
  prints the error line and exits COMPLETED for missing files
  (cat(1) semantics differ; v0 keeps init simple). Missing-file
  output therefore comes from the program.
- Controller `cat` spawns `native/base-cat` with the path text
  (strip one leading `/`), <=128 bytes enforced by spawn request
  validation; longer paths report `cat: path too long`.
- Manifest: embed `native/base-cat` (entry count 29 -> 30, inode 32);
  kernel pinned checks updated.

## Non-goals

- Writable files, multiple file arguments, stdin.
- Migrating version/hostname/uname/clear (follow-on per-tool gates).

## Acceptance criteria

- QEMU: `cat etc/os-release` prints NAME/ID lines produced by the
  spawned program; `cat missing` prints the program's error line;
  init responsive after; clean shutdown.
- Gate 47/48/49 probe regressions pass.
- `cargo check`/`clippy -D warnings`: kernel, controller, native-abi,
  base-cat, manifest-tool.

## Verification plan

- `make build`; QEMU probe (cat via program + prior gates).
- Verification boot suite re-run attempted; record result honestly
  (Gate 49 caveat applies).

## Evidence

- Spawn handler: `kernel/src/address_space.rs::spawn_native_tool`;
  root read does not depend on caller role beyond the READ grant
  (`root_device_call`), and uses current-user copies, so a spawned
  tool domain works without kernel changes to root_read itself.
- Implemented: boot record v1 (`root_capability` u64 field, 168
  bytes; version gate `<= 1`), optional second spawn grant (ROOT
  READ via control-plane boot root 4), `services/base-cat`,
  controller `cat` spawns it, manifest embeds `native/base-cat`
  (root entries 29 -> 30, inode 32).
- QEMU probe PASS: `cat etc/os-release` content with no
  `cat: spawn failed`, no auxiliary fault; `cat missing` prints the
  program's error line; Gate 47/48/49 regressions pass.
- Defect found by QEMU: per-byte console writes exhausted the
  auxiliary call budget (23) — second ROOT_READ returned the
  exhausted sentinel, which the tool treated as an oversize result
  and faulted. Fixed by bulk-translate-then-write (one console
  write per 64-byte chunk). Probe strengthened to assert absence of
  `cat: spawn failed` (substring checks on echoed input had masked
  the fault initially).

## Decisions and limitations

- Delegated gate: no review stop.
- Boot record grew 160 -> 168 bytes (a u64 root capability replaced
  the u32 `reserved`). A v0-built tool receiving a nonzero
  capability would misread the field — spawn only sets it for
  base-cat, built against the new ABI; base-echo is rebuilt with
  every image anyway.
- Missing-file output is printed by the program, which still exits
  COMPLETED (spawn success semantics) — documented v0 choice.
- Verification boot suite re-run still pending on Linux (Gate 49
  caveat).
