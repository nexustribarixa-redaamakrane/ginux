# /proc listing as a spawned program

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 57.

## Goal

`ls /proc` and `ls /proc/N` run as a standalone native program
(`services/base-proc`, measured root `native/base-proc`) spawned by
init. The controller's `list_proc_directory` builtin is removed,
leaving the controller with no listing builtins.

## Design

- base-proc: spawn text is the sub-path (`""` for /proc, `1` for
  /proc/1). Empty: enumerate host pids, print `<pid>/` per line.
  Numeric: verify the pid exists via STATUS, print `status`.
  Invalid: `ls: path not found or not a directory`.
- Grant: HostRead (same as base-ps) via the path-derived mode.
- Controller: `ls /proc[/N]` spawns base-proc with text after
  `proc/`; remove `list_proc_directory` and `next_process` if
  unused elsewhere (`show_init_status` uses proc_request directly
  and stays).
- Manifest embeds base-proc (entries 36 -> 37, inode 39); pins updated.

## Non-goals

- Full procfs emulation (`cat /proc/1/status` as a program is a
  follow-on using the same grant).

## Acceptance criteria

- QEMU: `ls /proc` lists `1/`; `ls /proc/1` prints `status`;
  `ls /proc/999` prints the error; no spawn failures; prior gates pass.
- check/clippy clean.

## Evidence

- Host-inspect grant + program pattern proven by Gate 57.
- Implemented: `services/base-proc`, HostRead grant for
  `native/base-proc`, controller `ls /proc[/N]` spawns it,
  `list_proc_directory`/`next_process` deleted, manifest embeds
  it (entries 36 -> 37).
- QEMU probe PASS: `ls /proc` lists `1/`, `ls /proc/1` prints
  `status`, `ls /proc/999` prints the program's error line, no
  spawn failures; Gate 47–57 regressions pass.
- Clippy clean: controller, kernel, base-proc, manifest-tool.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
