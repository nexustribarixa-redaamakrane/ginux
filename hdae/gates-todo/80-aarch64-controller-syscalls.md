# Gate 80: AArch64 controller syscall catalog and init probe

## Goal

Port the controller's Linux syscall boundary to AArch64 and measure how far
the embedded init/controller payload gets at EL0 from the measured root.

## Completed work

- [x] Controller syscall numbers are translated at the AArch64 boundary
  (`aarch64_syscall_number`) so the existing x86-numbered call sites reach the
  AArch64 gate: read/write/close/ioctl/dup/getpid/exit/uname/fcntl/
  gettimeofday/getrlimit/sysinfo/times/uid-gid family/getppid/getpgrp/
  getgroups/getpgid/getsid/gettid/clock_gettime/clock_getres/pselect6/dup3/
  pipe2/getrandom.
- [x] AArch64 gate grew: `dup`, `dup3`, `fcntl`, `gettimeofday`, `getrlimit`,
  `times`, `clock_getres`, `getuid`/`geteuid`/`getgid`/`getegid`, `getppid`,
  `getpgrp`/`getpgid`/`getsid`, `getgroups`, `sched_yield`, `pselect6`.
- [x] Opt-in probe harness: with `INIT.RUN` on the test disk the kernel runs
  the embedded controller at EL0 from the measured root with a bounded
  syscall trace. The normal smoke does not create the file.

## Evidence

- Probe serial:
  - `trace sys=29 a0=3 a1=0xC0204701` (control ioctl served),
  - `trace sys=179`, `trace sys=113` (sysinfo/clock),
  - `Ginux controller v0 (ring 3)`,
  - `Type 'help' for commands.`,
  - `trace sys=29 a0=6 ...` then `trace sys=93` and `init probe exit=1`.
- Normal smoke (no `INIT.RUN`): GICv2 PASS and GICv3 PASS.

## Finding / next gate

Init reaches its banner and command-loop message on AArch64, then exits when
the display fd (6) ioctl fails. Next: map the remaining controller descriptors
(4 root, 5 network, 6 display, 7 input) and implement or degrade the
display/input operations, then console input for the shell.
