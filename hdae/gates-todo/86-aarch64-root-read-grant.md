# Gate 86: AArch64 measured-root READ grant

## Goal

Give spawned tools the second boot-record capability for measured-root
access, and implement `ROOT_READ`/`READ_DIRECTORY` so `cat` and `ls` work
through init's shell.

## Completed work

- [x] Root capability handle registered in the native gate (`4`, matching
      the x86 control-plane boot root).
- [x] `NativeToolBootV0` for `base-cat`/`base-ls`/`base-login` carries the
      root grant; other tools get console WRITE only.
- [x] `ROOT_READ` (sub-op 2) served from the published measured root:
      request validation and bounded 64-byte reads.
- [x] `READ_DIRECTORY` (sub-op 3) served from `published_next_child` with the
      32-byte record header (size, next cursor, mode, name size) and name.

## Evidence

- Shell probe typing `cat etc/os-release`: the shell spawned
  `native/base-cat` from the measured root, the child read the file through
  `ROOT_READ` (request version 4, sub-op in the first argument, request
  pointer in the second) and the console showed both lines:
  `NAME=Ginux` and `ID=ginux`.
- Fixed en route: the root-call argument order (sub-op first) and the request
  version check (v4 tools send version 4).

## Remaining

- Finer per-path grants are still a single boot handle; a dedicated root
  object would narrow it.
