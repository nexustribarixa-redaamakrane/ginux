# Gate 79: AArch64 init/controller EL0 probe

## Goal

Determine how far the real embedded controller/init payload gets when run at
EL0 as a Linux-ABI process from the measured root on AArch64.

## Probe

- `boot_info.controller_runtime` is loaded with `load_measured_tool` and run
  at EL0 with a Linux startup stack (`/sbin/init`), console capability 1 and
  host-manage capability 2, in a private user root.
- Bounded syscall trace (diagnostic, removed after the probe).

## Finding

- Init entered EL0 and issued two syscalls:
  - `ioctl(fd=3, 0xC0204701)` - the Ginux control ioctl, served by the
    AArch64 bridge (Gate 74);
  - `exit(1)` as **syscall 60**, which is the x86_64 exit number. The
    AArch64 Linux exit is 93, so the gate returned `-ENOSYS` and the
    controller's `exit` looped instead of terminating.
- Root cause: the controller build still uses the x86_64 Linux syscall
  catalog (`LINUX_EXIT_SYSCALL`, `LINUX_WRITE_SYSCALL`, ...) on AArch64.

## Status: blocked on the controller syscall catalog port

Running init as PID 1 needs the controller to select AArch64 syscall numbers
(and the matching ABI entry), plus the broader domain/process surface. The FAT
probe was removed so the shipped bring-up image stays green at the verified
state.

## Next gate

- Port the controller's syscall catalog and entry to AArch64 (number table by
  target arch), then repeat this probe and add the missing operations one at
  a time.
