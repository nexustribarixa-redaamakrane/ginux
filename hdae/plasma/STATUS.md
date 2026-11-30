# HDAE Plasma Track Status

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

## Recovery checkpoint

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md` (discovery symlink to
  `.hdae/skills/hdae-development/SKILL.md`; load the full canonical file)
- Reload after context shift: required
- Active track: independent standalone-kernel KDE Plasma 6 track
- Track root: `hdae/plasma/`
- Branch: `ginux` in `nexustribarixa-redaamakrane/ginux` (fork)
- Base commit: `4d4a53bbcc09b16e56aa5eb671ac815f16f2b82f` (`bootable-kernel-final`)
- Active gate: none. This is non-gate maintenance. Gates 1-6 are accepted;
  Gates 1-2 and Gates 3-6 are committed and pushed (`540ab171`, `1c3318e1`,
  `58c43fda`, `1277f6c6`).
- Status: post-Gate 6 console work added spaced/colored tags, spinner job
  lines, initramfs/daemon boot messages, a UTF-8 test corpus, and a regenerated
  8x16 font using the IBM VGA OTB for authentic Hebrew glyphs. All changes are
  uncommitted; normal kernel image restored.
- Last evidence: `make check` and `make build` exit 0; `utf8-test` boot capture
  renders the multi-language corpus with green/red/grey tags and spinner job
  lines; Hebrew comes from `BmPlus_IBM_VGA_8x16.otb` at correct 8x16 size.
- Open decisions or limitations: Arabic/Indic/CJK/Tai glyphs are still
  rasterized from Noto/DejaVu or synthetic and remain imperfect; source-map
  licensing and Unicode approximations from Gates 5/6 stand; no commit
  authorization given for the current maintenance changes.
- Exact next action: obtain commit/push authorization for the current
  maintenance changes, or direct further glyph work.

## Governing outcome

Ginux remains an independent kernel with its own native graphics, display, and
input infrastructure. Qt receives native platform integration where
appropriate, upstream KDE components stay compatible with minimal divergence,
and Wayland interoperability is supported. KDE Plasma 6 on Ginux is the
ultimate milestone, reached only through genuine implementations and evidence.

## Confirmed review policy

- Gate 1: checkpoint, authorized 2026-11-27, accepted and closed 2026-11-28
  with explicit commit authorization.
- Gate 2: checkpoint, authorized 2026-11-27, accepted and closed 2026-11-28
  with explicit commit and push authorization.
- Gate 3: checkpoint, authorized 2026-11-28, accepted by the human on
  2026-11-28; uncommitted at the checkpoint.
- Gate 4: checkpoint, authorized 2026-11-28 with embedded source map and
  extended debugger scope. Not accepted; review required at every gate
  boundary. No batch delegation is authorized.
- Gate 5: checkpoint, authorized by direct human request 2026-11-29, accepted
  2026-11-29 with coverage/licensing limitations recorded.
- Gate 6: checkpoint, authorized by direct human request 2026-11-29, accepted
  2026-11-29 with Unicode algorithm approximations recorded.
- Gates 7-22: not authorized.
- The root `hdae/` ledger and its Gate 19-31 closure records are historical and
  remain unchanged by this track.

## Repository notes

- `docs/decisions/0004-hybrid-native-desktop.md` records the accepted hybrid
  architecture for this track and preserves the invariants of decision 0003.
- `hdae/plasma/gates-todo/`, `gates-done/`, and `gates-deferred/` are initially
  empty lifecycle directories.
- Gate positions in `PLAN.md` are proposals; the authoritative gate ledger is
  the filesystem under `hdae/plasma/gates-*/` once gate files exist.
