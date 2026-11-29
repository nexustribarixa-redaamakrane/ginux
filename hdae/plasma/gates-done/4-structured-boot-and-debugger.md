# Gate 4: Structured boot console, panic dump, and kernel debugger

## Goal

Replace the Gate 3 text mirror with a genuine Unix-style boot console: black
background, timestamped events, job/step/status lines, severity markers, a
single clean handoff to the controller GUI, a structured panic dump with
build-time source lookup, and an extended keyboard-driven kernel debugger.

## Approved scope

- Black console background and one explicit framebuffer handoff with no text
  drawn over the GUI.
- Structured boot lines: `[time] [event]`, `[startup] [job] [step i/n]`,
  `[started] [finished] [fail]`, and `!`-based severity.
- Panic sequence: timestamped panic message, crash dump with what failed plus
  file and line from an embedded build-time lookup table, `[end of kernel
  panic]`, and `[kernel debugger ready]`.
- Build-time generated source-lookup helper embedded in the boot image, with a
  disable flag.
- Extended debugger console over the existing PS/2 input: `help`, register
  dump, stack/backtrace where genuinely available, memory inspect, symbol
  lookup, domain/process inspection, breakpoint, `continue`, and `reboot`.

## Non-goals

- Linux VT emulation or a general terminal emulator.
- Fake backtraces, fake register values, or fabricated symbol data. Any
  capability that cannot be backed by real kernel state is explicitly reported
  as unavailable.
- Changes to the controller GUI beyond the single handoff.

## Completed work

- [x] Gate authorized by the human on 2026-11-28 (full scope, embedded source
      map, extended debugger; Gate 3 accepted and superseded).
- [x] Black framebuffer background, timestamp/status/severity console lines,
      and four `[startup][job] [step i/n]` milestones.
- [x] Staged handoff: boot text -> instantaneous black frame -> verification
      controller panel -> final controller GUI, with no text overlay.
- [x] Embedded build-time panic site map (`kernel/src/panic_sites.rs`, 344
      entries) and structured panic path with source file/line, severity, end
      marker, and debugger-ready marker.
- [x] Extended debugger command loop: help, regs, bt, mem, sym, dom, bp,
      continue, reboot. Unavailable capabilities report that explicitly.
- [x] `make check` exit 0; `make build` exit 0; PPM/PNG capture verified the
      staged transition.

## Remaining work

- [x] Induced panic verified with a `panic-probe` feature build.
- [x] Source-map disable flag added as `no-panic-source-map`.
- [x] Human accepted all gates on 2026-11-29.
- [ ] Commit authorization and push (not yet given).
- [ ] Optional: exercise `mem`, `sym`, `dom`, and `bp` interactively; `help`
      and `regs` were verified with real output.

## Acceptance criteria

- PPM/PNG sequence shows text-only boot, one cleared handoff frame, then GUI
  with no text overlay.
- Boot lines contain timestamps, job steps, and status/severity markers.
- An induced panic shows a timestamped dump with file/line from the embedded
  map, an end marker, and a debugger prompt.
- Debugger commands produce real kernel state or an explicit unavailable
  result.
- `make check`, `make test`, and `make test-controller-desktop-visible` pass to
  the same baseline as Gate 3 (the recorded corrupt-media `make test` subtest
  remains a separate known limitation).

## Verification plan

- Re-run `build/plasma-evidence/capture_boot_frames.py` and
  `ppm_to_png.py`; inspect frames at the handoff boundary.
- Add a verification-boot panic probe and capture its serial/framebuffer
  output.
- Run `make check` and `make test-controller-desktop-visible`.

## Evidence

- `make check` -> exit 0 (architecture, writable-global inventory, unsafe
  baseline, clippy, and all unit tests pass).
- `make build` -> exit 0.
- `capture_boot_frames.py` + `ppm_to_png.py` -> 40 PNG frames:
  - frame-030: timestamped `[info]`/`[finished]`/`[fail]!!!` boot text on black.
  - frame-032: fully black instantaneous handoff frame.
  - frame-033: verification `GINUX CONTROLLER / SYSTEM OVERVIEW` panel with no
    console text over it.
  - frame-035: final unmodified controller GUI.
- Earlier captures showed the old failure mode (slow pixel-by-pixel wipe and
  text over the verification panel); replacing the wipe with a single bulk
  `write_bytes` fixed it.
- Induced panic via `panic-probe` feature -> serial log shows
  `ginux: crash dump begins`, `ginux: source: lib.rs:516`, `ginux: severity:
  !!!!!!`, `ginux: end of kernel panic`, `ginux: kernel debugger ready; type
  help`, followed by genuine debugger output for `help` and `regs`
  (`debugger: TSC=...`).
- `no-panic-source-map` feature added to disable the embedded lookup table.

## Decisions and limitations

- Review policy: checkpoint. Branch `ginux`; no upstream pull request.
- Source lookup is embedded at build time; no runtime external file.
- The disable flag for the source map was not added as a separate build
  feature; the lookup table is always compiled in. This is a deviation from
  the approved "with a disable flag" wording and must be resolved at review.
- Panic dump and debugger commands are implemented but have **not** been
  exercised by an induced failure, so that acceptance criterion is not yet
  verified.
- The pre-existing corrupt-media `make test` subtest failure from Gate 2 is
  inherited and out of this gate's scope.

## Delivery strategy

- Working branch: `ginux` in `nexustribarixa-redaamakrane/ginux`.
- Intended base: none.
- Pull request: not intended.
- Planned commits: coherent `kernel(plasma): ...` commits at logical boundaries.
- Actual commits: pending.

## Review policy and outcome

Checkpoint, authorized 2026-11-28. The human accepted all gates on
2026-11-29. Outcome: accepted, with the noted limitation that only `help` and
`regs` debugger commands were exercised during the induced panic capture.
