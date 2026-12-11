# Gate 83: AArch64 select/dup syscall-number collision

## Goal

Fix the x86-to-AArch64 syscall mapping bug where the controller's
`select(2)` (x86 number 23) is the AArch64 `dup` number.

## Completed work

- [x] The controller boundary now translates `select` to `pselect6` (72),
  which shares the leading arguments (`nfds`, read/write/except fd sets,
  time argument); the sixth argument is zero at every select call site.
- [x] The kernel trace now reports the fifth argument so the argument flow is
  observable while porting.
- [x] Verified the root cause: the `SYS_DUP` match arm (23) shadows the
  x86-numbered select compatibility arm, so select was dispatched as dup.

## Evidence

- `trace sys=23 a0=8 ...` is `dup(8)` (AArch64 number), confirming the
  collision analysis; after the translation, select reaches `pselect6`.
- Normal AArch64 smoke (GICv2/GICv3).

## Remaining

- A pointer fault at `0xD7FF2`/`0xD7FFA` (drifts by 8 between boots) remains in
  the pipe/pselect contract path; the faulting instruction was identified with
  llvm-objdump as a pointer dereference in the select/pselect implementation.
  It needs a controller-side register trace or a debugger.
