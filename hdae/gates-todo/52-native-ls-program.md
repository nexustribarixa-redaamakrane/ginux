# Standalone native ls program

## Source

Delegated continuation (human directive 2026-12-08) after Gate 51.

## Goal

`ls [PATH]` runs as a standalone native program
(`services/base-ls`, measured root `native/base-ls`) spawned by
init, listing measured-root directories via ROOT_READ_DIRECTORY.
The controller's `list_directory` builtin is removed. `/proc`
listing stays a builtin (host inspection, not root content).

## Design

- base-ls: path from boot text (empty = root). Loops
  ROOT_READ_DIRECTORY with a 287-byte record buffer; writes
  `name/` for directories, `name` otherwise, one per line, in bulk
  (call-budget discipline from Gate 50). Invalid/not-a-directory
  prints `ls: path not found or not a directory` and completes.
- Kernel: `want_root` now also true for `native/base-ls`
  (path-derived, same as base-cat).
- Controller: `ls` with no arg or a non-proc path spawns base-ls;
  `ls /proc` and `ls /proc/N` keep the inspection builtin.
  Delete `list_directory`.
- Manifest embeds `native/base-ls` (entries 30 -> 31, inode 33);
  kernel pins updated.

## Non-goals

- Long-format `ls -l`, sorting, multiple paths, `/proc` as program.

## Acceptance criteria

- QEMU: `ls` shows root entries incl. `bin/` and `sbin/`; `ls etc`
  shows hostname/os-release/motd; `ls missing` prints the error
  line; no `ls: spawn failed`; prior gates pass.
- check/clippy clean for touched packages.

## Evidence

- Directory handler shares the ROOT READ grant
  (`root_device_call` dispatch), record format already used by the
  controller builtin (32-byte header: size, version, next_cursor,
  mode, name_size, name).
- Implemented: `services/base-ls`, spawn root-grant for
  `native/base-ls`, controller `ls` spawns it (except `/proc`),
  builtin `list_directory` deleted, manifest embeds the tool
  (entries 30 -> 31).
- QEMU probe PASS: `ls etc` lists hostname/os-release/motd/
  ginux-system-profile from the program with no spawn failure;
  `ls missing` prints the program error; `ls /proc` builtin intact;
  Gate 47–51 regressions pass.
- Clippy clean: controller, base-ls, kernel, manifest-tool
  (manifest `build_initramfs` gained a too-many-arguments
  allowance as tool params grew).

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
