# Gate 5: Unicode-oriented 8x16 VGA console font

## Goal

Extend the kernel console font from ASCII to a Unicode-keyed 8x16 IBM VGA
bitmap table covering CP437/OEM-US glyphs and as many additional Unicode
codepoints as the host's 8x16 console fonts provide, with UTF-8 decoding in the
console renderer.

## Approved scope

- Generated Unicode-keyed glyph table (`kernel/src/console_font.rs`) from
  `Uni2-VGA16`, `Uni3-Terminus16`, and `Lat15-VGA16`.
- UTF-8 decoding in `framebuffer_console::write` with `?` fallback for unmapped
  codepoints.
- Preserve the staged boot handoff and all Gate 4 behavior.

## Non-goals

- Inventing glyph bitmaps that are not present in any source font.
- Wide-character layout, bidirectional text, or full terminal emulation.

## Completed work

- [x] Gate authorized by direct human request on 2026-11-29.
- [x] Regenerated `kernel/src/console_font.rs` from `Uni2-VGA16` only, so every
      glyph is in the same IBM VGA 8x16 style. The table has 791 Unicode-keyed
      glyphs; mixed Terminus glyphs were removed after human clarification.
- [x] Console renderer decodes UTF-8 and falls back to `?` for unmapped
      codepoints.
- [x] `make check` exit 0; `make build` exit 0; boot capture verified Unicode
      text renders in the staged console.

## Remaining work

- [x] Human accepted all gates on 2026-11-29.
- [ ] Commit authorization and push.
- [ ] Licensing review for embedding kbd glyph data remains an open risk.
- [ ] Missing scripts render as `?` by explicit decision; no fake glyphs.

## Acceptance criteria

- `make check` and `make build` pass.
- The generated table contains CP437 box/smiley/accent glyphs and hundreds of
  additional Unicode codepoints.
- Boot captures remain clean; UTF-8 text renders using available glyphs.

## Verification plan

- `make check`, `make build`, and boot PPM/PNG capture inspection.

## Evidence

- `make check` -> exit 0; `make build` -> exit 0.
- `capture_boot_frames.py` + `ppm_to_png.py` -> 50 frames; frame-003 shows
  `[time] [finished] ginux: framebuffer boot console active` followed by a
  UTF-8 line with box-drawing and card-suit symbols rendered in 8x16 glyphs.
- Generated table: 791 codepoints, all from the single IBM-VGA-style source.
  A 32-character mixed-script sample found 19 present and 13 missing,
  including U+263A, U+2665, U+05D0 (Hebrew), U+0627 (Arabic), and U+0905
  (Devanagari). Those characters render as `?`.

## Decisions and limitations

- Checkpoint review on branch `ginux`; no upstream pull request.
- Codepoints absent from all source fonts render as `?`; this is explicit and
  not a fake glyph. The full "Plus" Unicode list in the request is therefore
  only partially covered.
- The glyph bitmaps come from Debian kbd console font packages (`Uni2-VGA16`,
  `Uni3-Terminus16`, `Lat15-VGA16`). Their license terms need review before
  this generated table is committed into an Apache-2.0 kernel.

## Delivery strategy

- Working branch: `ginux`; no pull request.
- Planned commit: `kernel(plasma): add Unicode 8x16 console font`.
- Actual commits: pending.

## Review policy and outcome

Checkpoint, authorized by direct request 2026-11-29. Human accepted all gates
on 2026-11-29. Outcome: accepted with the recorded coverage and licensing
limitations.
