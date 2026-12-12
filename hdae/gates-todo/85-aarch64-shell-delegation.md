# Gate 85: AArch64 init shell delegation

## Goal

Let the running init's shell delegate commands to measured-root tools while
init stays suspended, and service more than one spawn.

## Completed work

- [x] Per-root tool image buffers and `load_measured_tool_at(index, image)`:
  init runs at `0x200000` in user root 0 while a child (which links at the
  same address) runs in user root 1.
- [x] Child execution uses a separate stack (`0x4ff00000`) and boot record
  (`0x4fe00000`) so it cannot clobber the suspended init stack, and restores
  the parent root afterwards.
- [x] `A64S_THREAD_YIELD` (1003) + `aarch64_yield_current`: the managed loop
  rotates itself to the run-queue tail and hands the CPU back to the woken
  caller.
- [x] The managed loop now stays resident and services repeated spawn
  requests instead of exiting after one.

## Evidence

- Shell probe with the persistent loop: five `uname` commands in a row each
  delegated to `native/base-uname` from the measured root, printed
  `Ginux native`, and returned to the `ginux> ` prompt with zero
  `spawn failed` lines.
- Earlier single-shot loop evidence: first `uname` succeeded, later attempts
  reported `uname: spawn failed` (now fixed by the yield-based loop).
- Normal AArch64 smoke (GICv2/GICv3).

## Remaining

- The shell still runs with a single host capability; finer grants are a
  follow-on.
- Interactive tools that themselves spawn (nested `shell`) still need the
  loop to nest.
