# Full shell delegation

## Source

Delegated continuation (human directive 2026-12-08/09), batch
Gates 64–66 (cap set by human).

## Goal

base-shell delegates every file/process/time utility to its
standalone program via nested spawn: `ls`, `ps`, `uname`, `clear`,
`version`, `hostname` (in addition to echo/cat from Gate 64). The
shell keeps only dispatch, prompt, and `exit`.

## Design

- base-shell dispatch additions (all via spawn_child):
  - `ls [path]` → base-ls (text = path or "")
  - `ps` → base-ps
  - `uname` → base-uname
  - `clear` → base-clear
  - `version` → base-cat `etc/os-release`
  - `hostname` → base-cat `etc/hostname`
  - `cat proc/<pid>/status` → base-proc `status:<pid>` (mirror the
    controller's Gate 59 routing)
  - `ls /proc...` → base-proc (mirror controller Gates 58 routing)
- No kernel/manifest changes (all programs already embedded;
  grant modes already derived by path).

## Non-goals

- Nested depth beyond 1 (cap exists at 4); shell scripting.

## Acceptance criteria

- QEMU probe: in shell, `ls etc` lists hostname/os-release,
  `ps` shows the init row, `uname` prints `Ginux native`,
  `version` prints NAME=Ginux, `hostname` prints ginux,
  `cat /proc/1/status` prints Name/Pid lines, `exit` returns;
  no `: spawn failed` in the session; Gate 47–64 regressions pass.
- Clippy clean (base-shell).

## Evidence

- Nested spawn proven in Gate 64.
- Implemented: base-shell delegates ls/ps/uname/clear/version/
  hostname and proc-status to the standalone tools (mirroring the
  controller's routing); shell keeps prompt/dispatch/exit only.
- QEMU probe PASS: in-shell ls/ps/uname/version/hostname/proc-
  status all produce program output; no `: spawn failed` in the
  session; exit returns to init shell; Gate 47–64 regressions pass.
- Clippy clean (base-shell).

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
