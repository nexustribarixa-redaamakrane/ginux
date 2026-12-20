# Gate 95: AArch64 Linux ABI vectored I/O and lseek

## Goal

Extend the AArch64 Linux compatibility ABI with `lseek`, `readv` and `writev`,
the file-positioning and vectored-I/O calls used by ordinary C library I/O, and
prove them with the checked-in ELF64 ABI probe.

## Completed work

- [x] `SYS_LSEEK` (62) repositions a FAT file descriptor offset for
      `SEEK_SET`/`SEEK_CUR`/`SEEK_END`; negative targets return `EINVAL` and
      invalid descriptors return `EBADF`.
- [x] `SYS_READV` (65) and `SYS_WRITEV` (66) walk bounded user-space `iovec`
      arrays (two u64s each), validate user addresses and per-vector lengths,
      and delegate each vector to the existing read/write paths.
- [x] `SYS_WRITE` is factored into a shared helper so writev and write agree.
- [x] The ABI probe opens `HELLO.TXT`, learns its size with `lseek`, rejects
      negative/invalid seeks, reads the file into two buffers with `readv`,
      verifies the reassembled bytes, and emits two `writev` vectors to the
      console.

## Evidence

- QEMU serial: `a64-abi: lseek+readv OK`, `a64-abi: writev OK`, and the
  existing `a64-abi: file HELLO FROM FAT` / `a64-abi: exit 0` markers.
- Full AArch64 smoke (GICv2/GICv3) asserting the new markers.
- x86_64 baseline checks still pass (no x86 code path changed).

## Remaining

- `readv`/`writev` return early on the first error vector rather than keeping
  a partial-transfer count; no `pread64`/`pwrite64` or `fstat` yet.
- The iovec array is capped at 16 entries and each vector at 4096 bytes.

## Decisions and limitations

- This gate touches only AArch64-specific files, the ABI test fixture and the
  smoke harness; no x86_64 code path was changed.
- Observed while checking for regressions: `cargo check -p ginux-kernel
  --target x86_64-unknown-none` fails at committed HEAD because
  `run_spawn_child`/`run_spawn_child_depth` in `kernel/src/lib.rs` reference
  AArch64-only modules without a `#[cfg(target_arch = "aarch64")]` guard. This
  predates Gate 95 and belongs to the uncommitted native-distro tranche; it is
  out of this gate's scope and was not changed here. A fresh x86 boot build in
  this Windows environment also hits an unrelated `sha2` LLVM codegen error.
