# Native console utilities

## Source

Human direction to continue after Gate 47 (2026-12-08): Ginux is a full
native distro (ADR 0005). First base-userland slice: the operator console
gains real base utilities on the native ABI.

## Goal

Give the host init console the first set of Ginux base-system utilities —
`echo`, `cat`, `uname`, `version`, `hostname`, `clear` — implemented in
the controller/init on the native control ABI (measured-root read
operation 17/ROOT_READ), with no Linux userland involved.

## Approved scope

- Native ABI: add `NATIVE_ROOT_READ`, request/response sizes, and
  `NativeRootReadRequestV4` to `crates/native-abi` (mirrors the kernel's
  existing `ROOT_READ` handler; no kernel change).
- Utilities in the init shell:
  - `echo [ARGS...]` — join arguments with single spaces.
  - `cat PATH` — stream a measured-root file in 64-byte reads
    (kernel ROOT_MAX_READ_SIZE), translating LF to CRLF for the console;
    missing/invalid path reports `cat: no such file or directory`.
  - `uname` — system name line.
  - `version` — prints `etc/os-release` from the measured root.
  - `hostname` — prints `etc/hostname` from the measured root.
  - `clear` — ANSI clear-screen sequence.
- Help/completion entries via the existing command tree.
- Spec update in `specs/host/init-v0.md`; harness expectations in
  `tests/qemu/controller-console.sh`.

## Non-goals

- Separate spawnable tool programs (needs a kernel spawn ABI — Gate 49
  candidate); these utilities are init-console builtins for now.
- Shell scripting, variables, pipes, redirection, history.
- Writable files, permissions, or a host root filesystem (`cat` is
  read-only over the measured root, like `ls`).

## Remaining work

- [x] Native ABI root-read request type/constants.
- [x] Six utilities + command-tree entries in the controller.
- [x] Harness + spec updates.
- [x] Build, QEMU probe, verification boot suite.

## Acceptance criteria

- QEMU console: `echo hello ginux` prints `hello ginux`; `cat
  etc/os-release` prints `NAME=Ginux` / `ID=ginux`; `cat etc/hostname`
  prints `ginux`; `uname`, `version`, `hostname`, `clear` succeed;
  `cat missing` reports the error without crashing init.
- `tests/qemu/boot.sh` (verification image) still passes.
- No new kernel ABI code; utilities use only existing control ABI ops.

## Verification plan

- `cargo check` + `cargo clippy -D warnings` for
  `ginux-controller-runtime` and `ginux-native-abi`.
- `make build`, then QEMU probe driving the new commands.
- `make build-verification` + `tests/qemu/boot.sh` via Git Bash.

## Evidence

- Kernel `ROOT_READ` handler: `kernel/src/arch/x86_64/cpu.rs`
  `root_read` (request 48 bytes, max 64-byte reads, offset-addressed);
  constants in `specs/abi/control-v4.rs:129-140` previously had no
  Rust native-ABI client type.
- Implemented: `NativeRootReadRequestV4` + constants in
  `crates/native-abi`; `echo/cat/uname/version/hostname/clear` in the
  controller (`cat_root_file` streams via ROOT_READ).
- Controller relocation count is now 161, so the controller cap raised
  160 -> 176 (`kernel/src/native_elf.rs`); verification boot re-proven
  at 176 (256 double-faulted in Gate 47 testing — frame-size ceiling is
  empirical, keep growth minimal).
- QEMU probe PASS for all six utilities (echo output, os-release via
  cat/version, hostname file, uname line, clear sequence, missing-file
  error) plus Gate 47 init transitions and clean shutdown rc=0.
- `tests/qemu/boot.sh` PASS ("Boot test passed") on the rebuilt
  verification image.
- `cargo check`/`clippy -D warnings` clean for
  `ginux-controller-runtime` + `ginux-native-abi`; fmt clean for both
  packages.

## Decisions and limitations

- Checkpoint gate: stop for human review on completion, before the
  spawn-ABI work (Gate 49 candidate).
- Utilities are builtins in PID 1 for v0; the spec records the
  separate-program model as follow-on (see `specs/host/init-v0.md`).
