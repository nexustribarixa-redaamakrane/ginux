# Gate 82: AArch64 pipes, poll and select

## Goal

Implement the descriptor subsystem the controller's pipe/fionread contract
needs on AArch64: pipes, poll, select/pselect6, dup/dup3/dup2 and fcntl.

## Completed work

- [x] Descriptor table sized to Linux's 1024 entries; descriptors 0-7 are the
  host process's fixed console/control set so pipes start above them.
- [x] Pipes: `pipe2` (validates flags, honours `O_NONBLOCK`/`O_CLOEXEC`),
  shared 256-byte ring per pipe, read/write with EOF, `EAGAIN` and `EPIPE`,
  and dup-aware "is the other end still open" detection.
- [x] `fcntl`: `F_GETFD`/`F_SETFD` (CLOEXEC), `F_GETFL`/`F_SETFL`
  (access mode + `O_NONBLOCK`).
- [x] `FIONREAD` ioctl for pipe ends.
- [x] `dup`/`dup3` (equal-fd and flag validation, CLOEXEC, target release) and
  an x86-numbered `dup2` compatibility entry.
- [x] `poll` (x86-numbered compatibility), `select` (x86-numbered
  compatibility) and `pselect6`: fd-set readiness over pipes/console, with
  the kernel's validation order (EINVAL nfds, EFAULT pointers, EINVAL time,
  EBADF descriptor).

## Evidence

- Probe: `pipe2` invalid flags and nonblocking creation, `fcntl` read/write
  flags, and `dup` execute on AArch64.
- Remaining probe fault: an EL1 alignment fault (`esr=0x96000021`,
  `far=0xD7FF2`) after the dup stage. The faulting instruction is
  `ldr x8, [x8]` with `x8 = 0xD7FF2` (device memory), so a pointer is
  corrupted on the EL1 path; it needs a debugger session (symbolized ELR,
  register history) rather than further blind bisection.
- Normal `aarch64-smoke.sh` run (GICv2/GICv3) with the new descriptor code.

## Next

- Debug the alignment fault and finish the pipe contract.
