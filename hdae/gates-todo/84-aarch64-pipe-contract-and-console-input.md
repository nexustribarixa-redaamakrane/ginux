# Gate 84: AArch64 pipe contract and console input

## Goal

Finish the descriptor/pipe conformance contract and give init's shell a real
input path on AArch64.

## Completed work

- [x] Removed the `23 => select` compatibility arm: it shadowed `dup` (both
  are 23 on AArch64) and routed `dup(8)` into select with a stale time
  pointer - the source of the `0xD7FF2` fault. Select is now delivered as
  `pselect6` from the controller boundary (Gate 83).
- [x] `pselect6` validates the whole timespec (`tv_sec >= 0`, `tv_nsec` in
  range), matching Linux's EINVAL semantics.
- [x] PL011 receive support (`uart::read_byte`, RXFE polling) and blocking
  single-byte `read(0)` for the host console.
- [x] The controller reports `Linux runtime pipe accounting validated`.

## Evidence

- Probe serial: sysinfo, getrandom, resource limits, process identity,
  timekeeping and pipe accounting all validated; the controller then enters
  its shell input loop (read stdin, clock, yield, input ioctl).
- Interactive shell probe (`build/shell-probe.py`): waits for the
  `ginux> ` prompt, types `help`, and captures the full command table
  (`Available Commands: help, status, components, ls, ps, domain, network,
  test, shutdown, init, echo, cat, uname, version, hostname, clear, login,
  shell`) - init runs at EL0 to an interactive shell.
- Normal AArch64 smoke (GICv2/GICv3).

## Remaining

- Wire console input to the shell's expectations (line editing/echo) and
  continue through the remaining controller contracts.
