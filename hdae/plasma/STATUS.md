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
- Active gate: none. Gates 1-6 accepted; Gates 1-2 committed/pushed
  (`540ab171`, `1c3318e1`), Gates 3-6 recorded in `gates-done/` but uncommitted.
- Status: Gate 4 structured console, panic dump/debugger; Gate 5 IBM VGA 8x16
  Unicode font; Gate 6 Unicode 18.0 console algorithms. Final `make check` and
  `make build` both exit 0 with the normal (non-probe) kernel image restored.
- Last evidence: boot PPM/PNG frames show text -> black -> verification panel ->
  final GUI; induced panic shows source `lib.rs:516`, severity markers, end
  marker, debugger prompt, and real `help`/`regs` output; `make check` and
  `make build` exit 0.
- Open decisions or limitations: only `help` and `regs` debugger commands were
  exercised; Gate 5 coverage/licensing and Gate 6 algorithm approximations are
  accepted limitations; Gate 2's corrupt-media `make test` subtest remains
  deferred; no upstream endorsement is claimed.
- Exact next action: obtain commit/push authorization for the accumulated
  Gates 3-6 changes.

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
