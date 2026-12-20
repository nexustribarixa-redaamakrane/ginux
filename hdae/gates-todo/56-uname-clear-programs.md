# uname/clear as spawned programs

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 55.

## Goal

`uname` and `clear` become standalone native programs
(`services/base-uname`, `services/base-clear`; measured root
`native/base-uname`, `native/base-clear`). The controller's last two
trivial builtins are removed; every base utility is now a spawned
program.

## Design

- base-uname: writes `Ginux native\r\n` to console, exits COMPLETED.
  Validates boot record (console != 0); no root grant.
- base-clear: writes `\x1b[2J\x1b[H`, exits COMPLETED.
- Spawn grants unchanged (console WRITE only; want_root/want_read
  false via path checks).
- Manifest embeds both (entries 33 -> 35, inodes 36/37); kernel
  pins updated. One combined gate: both programs.
- Remove COMMAND_UNAME/COMMAND_CLEAR builtin bodies (keep command
  ids/tree entries, now dispatching to spawn_tool).
- Probe: uname + clear still work; no spawn failures.

## Non-goals

- Flags/options for either tool.

## Acceptance criteria

- QEMU probe passes (Gate 47–55 regressions).
- check/clippy clean for touched packages.

## Evidence

- Spawn pattern proven Gates 49–55.
- Implemented: `services/base-uname`, `services/base-clear`,
  manifest embeds both (entries 33 -> 35), controller dispatches
  spawn for both; the last trivial builtins are gone (every base
  utility is now a spawned program).
- QEMU defect found: the kernel console-write filter rejected ESC
  (0x1b), so the ANSI clear sequence faulted the tool. Kernel now
  admits ESC in console writes (alongside CR/LF/backspace/graphic)
  — legitimate console output, still rejects other control bytes.
- QEMU probe PASS with spawn-failure absence checks for
  uname/clear; Gate 47–55 regressions pass.
- Clippy clean: controller, kernel, base-uname, base-clear,
  manifest-tool.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
