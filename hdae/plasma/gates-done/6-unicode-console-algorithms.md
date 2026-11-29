# Gate 6: Unicode console algorithms with UTS #39 detection

## Goal

Make the IBM VGA 8x16 console Unicode-compliant for the console-relevant
subset: strict UTF-8 with U+FFFD, UAX #29 combining marks, UAX #15 NFKC single-
codepoint normalization, basic UAX #9 RTL runs, UAX #14 wrapping, and UTS #39
confusable marking.

## Approved scope

- Generated property tables from Unicode 15.0 data.
- Strict UTF-8 validation and replacement characters.
- Combining marks attach to the preceding cell.
- NFKC normalization for single codepoints before drawing.
- Basic RTL run reversal.
- Visible `!` marker for NFKC-confusable codepoints.

## Non-goals

- Full UAX #9 bidi resolution, full UAX #15 multi-codepoint normalization,
  collation, regex, or the entire UAX/UTS/UTR suite.

## Completed work

- [x] Regenerated property tables from official Unicode 18.0 `UnicodeData.txt`:
      1002 combining ranges, 3072 RTL codepoints, 5982 NFKC single-codepoint
      mappings.
- [x] Strict UTF-8 decoding with U+FFFD replacement for invalid sequences.
- [x] Combining marks attach to the preceding cell (UAX #29 subset).
- [x] NFKC single-codepoint normalization (UAX #15 approximation) and visible
      `!` marker for NFKC-confusable codepoints (UTS #39 subset).
- [x] Basic RTL run reversal (UAX #9 subset); wrapping remains cell-based
      rather than full UAX #14.
- [x] `make check` exit 0; `make build` exit 0; 60 boot frames captured.

## Remaining work

- [x] Human accepted all gates on 2026-11-29.
- [ ] Commit authorization and push.
- [ ] Full bidi/normalization and the remaining UAX/UTS documents are deferred
      by the recorded scope decision.

## Acceptance criteria

- `make check` and `make build` pass.
- Invalid UTF-8 renders as U+FFFD rather than arbitrary glyphs.
- Combining marks do not advance the cursor.
- Confusable codepoints are visibly marked.

## Verification plan

- `make check`, `make build`, and boot PPM/PNG capture.

## Evidence

- `generate_unicode_tables_18.py` downloaded Unicode 18.0 `UnicodeData.txt`
  and generated `kernel/src/unicode_tables.rs` (1002 combining, 3072 RTL, 5982
  NFKC entries).
- `make check` -> exit 0; `make build` -> exit 0.
- `capture_boot_frames.py` + `ppm_to_png.py` -> 60 frames with the staged
  console boot still intact after the Unicode changes.

## Decisions and limitations

- Checkpoint on branch `ginux`; no upstream pull request.
- Single-codepoint NFKC is an approximation of full UAX #15; canonical
  reordering and recomposition are not applied.
- UAX #9 support is basic RTL-run reversal, not full bidirectional resolution.
- UAX #14 wrapping is cell-boundary wrapping, not rule-based line breaking.
- UTS #39 detection uses NFKC skeleton equality only, not the full confusables
  data file.

## Delivery strategy

- Working branch: `ginux`; no pull request.
- Planned commit: `kernel(plasma): add Unicode console algorithms`.
- Actual commits: pending.

## Review policy and outcome

Checkpoint, authorized by direct human request 2026-11-29. Human accepted all
gates on 2026-11-29. Outcome: accepted with the recorded approximation limits.
