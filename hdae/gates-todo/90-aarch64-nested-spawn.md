# Gate 90: AArch64 nested spawn

## Goal

Support a spawned tool that itself spawns (e.g. `base-shell` running
`base-uname`), as the x86_64 managed loop does (Gate 64), on AArch64.

## Design

- EL0 frame resume: `ginux_aarch64_enter_el0_frame` restores a saved
  `ExceptionFrame` (x0-x30, ELR, SPSR) and `SP_EL0`, returning to the kernel
  continuation on exit or on a nested-spawn sentinel.
- When a tool running under the managed loop stages a spawn request, the
  native gate saves its EL0 frame and unwinds to the runner
  (`return_to_kernel` with `NESTED_SPAWN_SENTINEL`) instead of blocking on
  the scheduler.
- The runner recurses: it runs the child to completion, records the outcome
  with `complete_tool_spawn`, then resumes the parent from its saved frame.
- Each depth gets its own user root (`0x200000` tool window), stack and boot
  record area; TTBR0 is saved/restored around each level.

## Evidence

- Shell probe: at init's prompt `shell` started `native/base-shell`; at its
  `ginux-sh> ` prompt `uname` spawned the grandchild and printed
  `Ginux native` (a spawn requested by a tool the loop was already running).
- Per-tool second capability: file tools get measured-root READ (4),
  `base-ps`/`base-proc`/`base-shell` get host MANAGE (2).
- Normal AArch64 smoke (GICv2/GICv3).
