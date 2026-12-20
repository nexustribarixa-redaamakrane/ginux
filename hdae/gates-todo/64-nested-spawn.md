# Nested spawn (tools spawning tools)

## Source

Delegated continuation (human directive 2026-12-08/09), batch
Gates 64–66 (cap set by human: "how many maximum gates... then
continue" — three more gates maximum in this tranche).

## Goal

A spawned tool can spawn a child tool: when `spawn_native_tool`'s
tool suspends itself via SPAWN_TOOL (no lifecycle event), the
kernel runs the child from the same managed-loop context, records
the outcome, resumes the parent tool, and repeats until the parent
actually exits. Depth-capped (4). Proven by base-shell delegating
`echo` and `cat` to base-echo/base-cat via nested spawn.

## Design

- `spawn_native_tool` tail becomes a loop:
  execute → lifecycle event? validate+return : take pending spawn
  request → run child recursively (depth+1) → complete_tool_spawn →
  `cpu::resume_native_controller(parent)` → repeat.
- New `ToolSecondGrant::HostManage` variant (boot root 0, object 1,
  MANAGE): the shell's second handle (carried in boot-record
  `root_capability`) passes the `container_control` MANAGE gate for
  SPAWN_TOOL/QUERY. Shell loses its root-READ grant (delegates cat).
- Grant derivation factored into
  `address_space::tool_spawn_grants(path)` shared by lib.rs and the
  nesting loop.
- Depth parameter (cap 4) on `spawn_native_tool`.

## Non-goals

- Shell delegation for ls/ps/proc/uname/clear (Gate 65).
- Dedicated spawn-object capability (MANAGE-on-host for the shell
  is the v0 tradeoff, documented).

## Acceptance criteria

- QEMU probe: shell `echo` (nested base-echo) and shell `cat`
  (nested base-cat) produce output; no `: spawn failed` anywhere
  in the shell session; shell exits cleanly; Gate 47–63
  regressions pass.
- Clippy clean: kernel, controller, base-shell.

## Evidence

- Resume mechanics: `resume_container_lifecycle` (scheduler.rs)
  is domain-generic; `resume_native_controller` re-enters a
  suspended domain with its saved context; SPAWN suspend returns
  `u64::MAX` through `ginux_user_return_kernel` exactly like exit.
- Implemented: `ToolSecondGrant::HostManage` (boot root 0, object
  1); `tool_spawn_grants(path)` policy shared by managed loop and
  nesting loop; `spawn_native_tool` tail loops
  execute→(no event)→run child→complete→resume parent→repeat,
  depth cap 4; base-shell grants = console RW + host MANAGE and
  delegates echo/cat (builtin streaming removed).
- QEMU probe PASS: shell `echo hi from shell` prints LF-only
  output (proves nested base-echo ran; the old builtin wrote
  CRLF), shell `cat etc/hostname` prints `ginux` via nested
  base-cat, exit returns cleanly; Gate 47–63 regressions pass.
- Clippy clean: kernel, base-shell.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending
  (Gate 62 classification stands).
