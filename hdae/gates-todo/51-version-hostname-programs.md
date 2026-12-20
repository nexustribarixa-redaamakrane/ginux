# version/hostname via spawned base-cat

## Source

Delegated continuation (human directive 2026-12-08) after Gate 50.

## Goal

`version` and `hostname` console commands spawn `native/base-cat`
with fixed paths (`etc/os-release`, `etc/hostname`) instead of the
controller's builtin root reader. Removes `cat_root_file` from the
controller, leaving `uname`/`clear` as the only trivial builtins.

## Design

- Controller `COMMAND_VERSION` / `COMMAND_HOSTNAME` call
  `spawn_tool(..., b"native/base-cat", b"cat", path)`.
- Delete `cat_root_file` (dead after migration).
- Probe: `version` prints NAME/ID lines with no `cat: spawn failed`;
  `hostname` prints `ginux` likewise. `uname`/`clear` unchanged.

## Non-goals

- New programs; `uname`/`clear` migration (trivial builtins stay).

## Acceptance criteria

- QEMU probe passes (Gate 47–50 regressions + new absence checks for
  version/hostname spawn failures).
- `cargo check`/`clippy -D warnings` clean: kernel (lib.rs caller
  unchanged), controller.

## Evidence

- Pattern proven by Gates 49/50.
- Implemented: `version`/`hostname` spawn base-cat with fixed
  paths; `cat_root_file` builtin deleted from the controller
  (unused root-read imports removed).
- QEMU probe PASS with new absence checks (`cat: spawn failed`
  after version/hostname), full Gate 47–50 regressions, clean
  shutdown rc=0.
- Controller clippy clean.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run still pending
  (Gate 49 caveat).
