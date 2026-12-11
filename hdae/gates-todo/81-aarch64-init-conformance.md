# Gate 81: AArch64 init conformance progress (controller at EL0)

## Goal

Keep the real controller/init running on AArch64 by satisfying its own Linux
conformance contracts one at a time, with a memory-backed display surface so
it can render headlessly.

## Completed work

- [x] Controller syscall boundary translates x86_64 numbers to AArch64
  (Gate 80).
- [x] Memory-backed display surface (1024x768, format 1) mapped EL0-accessible
  only while init runs; display QUERY/MAP/RESET/WRITE_PIXEL/FILL_RECT.
- [x] Input operation reports "no event".
- [x] Kernel image W^X split capacity raised to 16 L3 regions (the display
  surface grew the image past the old arbitrary cap of 8).
- [x] AArch64 gate: `sysinfo` (live allocator accounting), `getrandom`
  (flag validation, EFAULT), `getrlimit` (resource mask, per-resource values),
  `uname` pointer validation, `clock_gettime` (CLOCK_REALTIME from the UEFI
  epoch, clock-id validation, EINVAL before EFAULT), `clock_getres`,
  `gettimeofday`, x86-numbered `time` compatibility, `getpgid`/`getsid`/
  `getgroups`, `dup`/`dup3`, `fcntl`.
- [x] Controller `uname` contract is now architecture-aware (`aarch64`
  machine on AArch64).
- [x] Opt-in probe harness (`INIT.RUN` on the test disk) with a bounded
  syscall trace.

## Evidence (probe, GICv3 boot)

- `Ginux controller v0 (ring 3)`, `Type 'help' for commands.`
- Validated contracts: `sysinfo accounting`, `getrandom`, `resource-limit
  queries`, `process identity`, `timekeeping`.
- Next failure: `runtime pipe creation failed: -ENOSYS` (pipe2/poll/select
  not implemented).

## Remaining

- Pipes, poll/select/pselect6, fcntl flags, dup2 error semantics.
- Then the remaining controller contracts and its interactive loop.
