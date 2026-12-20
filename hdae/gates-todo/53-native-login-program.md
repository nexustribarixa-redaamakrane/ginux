# Native login program (interactive spawn)

## Source

Delegated continuation (human directive 2026-12-08) after Gate 52.

## Goal

First interactive native tool: `services/base-login` prompts on the
console, reads a line via `NATIVE_CONSOLE_READ_LINE_OPERATION`,
compares it with the measured-root `etc/hostname` contents, and
reports `login: accepted` / `login: rejected`. Wired as the `login`
console command. Proves spawned tools can take console input.

## Design

- Boot record v1 gains meaning for `root_capability` reuse: no —
  spawn grants are derived from the tool path in the kernel
  (`want_root` pattern). Add `want_console_read` for
  `native/base-login`: console grant rights become READ|WRITE on
  object 2 (single grant via the existing one-grant constructor),
  and no root grant.
- base-login: validate record (console != 0), write
  `login: ` prompt, call op 31 with a 64-byte buffer, read
  etc/hostname via... it has no root grant; instead the expected
  name is passed as boot text by init (`etc/hostname` contents are
  known to init? No — init must not hardcode). Alternative: give
  base-login BOTH grants (console READ|WRITE + root READ) by
  extending the spawn grant matrix: base-cat/ls get root READ;
  base-login gets console READ|WRITE + root READ (two grants:
  first = console RW, second = root READ).
- Line length <= 64 (console read capacity param). Compare with
  file contents (trim trailing LF). Print result, exit COMPLETED
  either way (v0).
- Controller: `login` command spawns base-login (no text).

## Non-goals

- Real authentication, users, passwords, sessions (v0 proof only).
- Getty/respawn integration (login remains a manual command).

## Acceptance criteria

- QEMU: `login` prompts; typing `ginux` → `login: accepted`;
  typing `bogus` → `login: rejected`; no spawn failure reported;
  init responsive after; prior gates pass.
- check/clippy clean.

## Evidence

- `console_read_line` (op 31) requires object-2 READ and echoes
  input itself; capacity <= CONSOLE_MAX_LINE_BYTES (256).
- Implemented: optional console READ|WRITE spawn grant
  (`want_console_read` for base-login, plus root READ), boot record
  v1 root capability carries the root handle, `services/base-login`,
  manifest embeds `native/base-login` (entries 31 -> 32),
  controller `login` command.
- QEMU probe PASS: prompt, kernel-echoed input, `login: accepted`
  for the hostname, `login: rejected` for a wrong name, no spawn
  failure; Gate 47–52 regressions pass.
- Defect found by QEMU: `copy_from_current_user` rejects empty
  ranges, so a spawn with empty text (login) failed synchronously
  in the trap. Trap now skips the text copy when size is 0.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
- Expected-name source is the measured root hostname file; this is
  a console-interaction proof, not an authentication mechanism.
