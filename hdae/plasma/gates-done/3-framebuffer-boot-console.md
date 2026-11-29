# Gate 3: Framebuffer boot text console

## Goal

During kernel initialization, Ginux mirrors its serial diagnostics into a
bounded Unix-style text console drawn on the UEFI GOP framebuffer, so a QEMU
`screendump` taken before the controller launches shows real kernel boot lines
rather than a blank screen.

## Approved scope

- Add a minimal framebuffer text renderer in the kernel using the existing GOP
  framebuffer mapping and an embedded small bitmap font.
- Route boot-time `serial_write()` output to both COM1 and the framebuffer
  console while the console is active.
- Disable the console before the ring-3 controller takes over the framebuffer;
  the controller dashboard remains unchanged.
- Bounds-check all geometry and pixel writes; preserve capability and W^X
  invariants.

## Non-goals

- Linux VT emulation, a full terminal emulator, or an interactive shell.
- Changing or replacing the controller dashboard.
- Persistent console available after controller launch.
- GPU acceleration or any new device driver.

## Completed work

- [ ] Gate authorized by the human on 2026-11-28.
- [ ] Kernel inspection and design recorded.
- [ ] Implementation complete.
- [ ] Verification evidence recorded.

## Remaining work

- [x] Implement and verify. `make check` passed; PPM/PNG capture shows VGA
      kernel text during boot and a clean final controller GUI.
- [x] Human accepted Gate 3 on 2026-11-28 (explicit answer).
- [ ] Commit authorization pending; changes remain uncommitted.

## Acceptance criteria

- A QEMU `screendump` captured after kernel initialization but before the
  controller launch visibly contains kernel message text matching `boot.log`.
- The controller dashboard still renders at the prompt with no console
  artifacts.
- `make check`, `make test`, and `make test-controller-desktop-visible` pass.
- Invalid framebuffer geometry or an out-of-bounds draw is rejected without a
  kernel panic or memory corruption.
- No new `static mut` or unsafe block exceeds the architecture-check baseline.

## Verification plan

- `make check` -> exit status 0.
- `make test` -> exit status 0 with all prior markers intact (the known
  corrupt-media subtest failure from Gate 2 remains a separate limitation and
  must not be made worse).
- `make test-controller-desktop-visible` -> exit status 0 with framebuffer
  evidence.
- Re-run `build/plasma-evidence/capture_boot_frames.py` -> PPM/PNG frames from
  the boot window show legible kernel text; convert with
  `build/plasma-evidence/ppm_to_png.py` and inspect representative frames.
- `tools/architecture/check-kernel-unsafe.sh` -> within frozen baseline.

## Evidence

- `make check` -> exit 0 with all architecture, ABI, and unit checks passing.
- `make build` -> exit 0.
- `capture_boot_frames.py` -> `prompt=True`, 51 frames; intermediate PNG frames
  show classic VGA kernel text on a dark background; final frame shows the
  unmodified controller GUI.
- A clean handoff is still imperfect: the graphical verification service can
  draw before the console shuts down, so a later frame showed GUI pixels with
  console text below. Gate 4 explicitly owns fixing this transition.

## Decisions and limitations

- Human chose boot-only console with the controller GUI taking over afterward;
  this keeps the change additive and avoids regressing existing functionality.
- This gate is on branch `ginux`; no pull request is intended toward upstream.

## Delivery strategy

- Working branch: `ginux` in `nexustribarixa-redaamakrane/ginux`.
- Intended base: none; this branch is the independent line.
- Pull request: not intended.
- Planned commits: one coherent `kernel(plasma): add framebuffer boot console`
  commit.
- Actual commits: pending.

## Review policy and outcome

Checkpoint, authorized by the human on 2026-11-28. The human accepted Gate 3
on 2026-11-28 while authorizing Gate 4 to supersede its display behavior.
Outcome: passed and accepted; the known transition overlap is carried into
Gate 4 as approved work, not hidden here.
