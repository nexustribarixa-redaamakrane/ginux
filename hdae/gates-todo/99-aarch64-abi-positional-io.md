# Gate 99: AArch64 Linux ABI positional I/O

## Goal

Finish the file-positioning I/O surface with `pread64` and `pwrite64`, proving
that positional reads do not disturb the descriptor's own offset.

## Completed work

- [x] `pread64` (67) reads a FAT file at an absolute offset without changing
      the fd offset; pipes return `ESPIPE` and negative offsets return `EINVAL`.
- [x] `pwrite64` (68) writes to console descriptors (offset ignored, like the
      existing write path) or into a bounded in-memory file slot; pipes,
      invalid offsets and out-of-capacity writes are rejected.
- [x] The ABI probe reads "HELL", `pread64`s offset 0 (also "HELL"), then reads
      the next four bytes ("O FR"), proving `pread64` left the offset at 4; it
      also checks a negative offset and a console `pwrite64`.

## Evidence

- QEMU serial: `a64-abi: pread64 OK`, `a64-abi: pwrite OK`.
- Full AArch64 smoke (GICv2/GICv3) asserting both new markers.

## Remaining

- File-slot `pwrite64` only mutates the in-memory measured-root copy; it is
  not persisted back to the FAT image.
- No `preadv`/`pwritev` or `copy_file_range` yet.
