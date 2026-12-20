# Tranche close-out (Gates 64–66 hardening)

## Source

Delegated continuation (human directive 2026-12-08/09); human capped
this tranche at Gate 66.

## Goal

Final hardening and documentation for the Gates 47–65 native-distro
tranche: spec accuracy for nested spawn + second-grant modes,
probe/harness final pass, and an honest STATUS checkpoint.

## Scope

- `specs/host/init-v0.md`: spawn section updated for nested spawn
  (depth cap, deferred pattern reuse), second-grant modes
  (RootRead/HostRead/HostManage), shell as a first-class program.
- Harness: add `shell` session to controller-console.sh command
  sequence (echo + cat + exit under ginux-sh>) and expected
  `ginux-sh> ` marker.
- STATUS.md: tranche summary with evidence links per gate and the
  open caveats (boot.sh concurrent-tree failure from Gate 62,
  Rocky gate, stack-symbols regeneration, Linux runs).
- Full clippy sweep of touched packages; final probe run.

## Non-goals

- New features; fixing the Gate 62 concurrent-tree failure.

## Acceptance criteria

- Spec matches implementation (grant modes, nesting depth, shell
  delegation).
- Harness syntax clean; probe PASS.
- STATUS records tranche outcome + caveats.

## Evidence

- Gates 47–65 gate files.
- Spec updated: nested spawn (depth cap 4, deferred pattern),
  second-grant modes (RootRead/HostRead/HostManage), shell
  delegation, boot runlevel.
- Harness: shell session commands + `ginux-sh> `/`hi from shell`
  expectations; `bash -n` clean.
- Full clippy sweep clean (kernel, controller, native-abi, all
  eight base-* tools, manifest-tool, `-D warnings`).
- Final QEMU probe PASS (Gates 47–65 surface end-to-end).
- STATUS.md tranche checkpoint written.
- Tranche complete at Gate 66 per human cap; no further gates
  created in this tranche.

## Decisions and limitations

- Delegated gate: no review stop. This is the last gate of the
  tranche; further work needs a new human directive.
