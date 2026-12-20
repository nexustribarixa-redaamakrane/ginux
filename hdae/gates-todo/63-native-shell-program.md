# Native shell program (base-shell)

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 62.

## Goal

`shell` console command spawns `services/base-shell`
(`native/base-shell`): an interactive read-eval loop (prompt
`ginux-sh> `, one line per iteration) handling `echo`, `exit`, and
delegating file output by streaming measured-root files itself
(root READ grant, bulk writes). Nested spawn (shell → tools)
deferred to Gate 64.

## Design

- Grants: console READ|WRITE (like login) + root READ second grant.
- Loop: prompt → op31 read line (≤64) → dispatch:
  - `exit` → COMPLETED.
  - `echo...` → print rest of line.
  - `cat <path>` → ROOT_READ stream (bulk, LF→CRLF translate).
  - anything else → `ginux-sh: unknown command`.
- Controller: `shell` command spawns base-shell (no text).
- Manifest embeds base-shell (entries 37 -> 38, inode 40); pins +
  path-derived grants (root + console_read) updated.

## Non-goals

- Nested spawn; builtins beyond echo/cat/exit; editing/history.

## Acceptance criteria

- QEMU probe: `shell` → prompt → `echo hi` prints `hi` →
  `cat etc/hostname` prints `ginux` → `exit` returns to init shell;
  no spawn failure; prior gates pass.
- Clippy clean.

## Evidence

- Interactive tool pattern proven by Gate 53 (login); root
  streaming by Gate 50 (base-cat).
- Implemented: `services/base-shell` (echo/cat/exit loop), grants
  console READ|WRITE + root READ via path-derived modes, embedded
  (entries 37 -> 38), controller `shell` command.
- Controller relocation count reached 179: cap raised 176 -> 192
  (`native_elf.rs`). Verification image at 192 boots past the
  controller launch to the pre-existing Gate 62 dependency-mapping
  mismatch (no frame-overflow double fault as seen at 256).
- QEMU probe PASS: `shell` prompt, `echo hi from shell`, shell
  `cat etc/hostname`, unknown-command line, `exit` returns to init
  shell; Gate 47–62 regressions pass.
- Clippy clean: controller, kernel, base-shell, manifest-tool.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending
  (Gate 62 classification stands).
