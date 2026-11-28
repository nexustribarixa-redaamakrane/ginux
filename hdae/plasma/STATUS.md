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
- Active gate: none. Gate 2 was accepted, closed, committed, and pushed on
  2026-11-28. Gate 1 was accepted, closed, and committed as `540ab171` on
  2026-11-28.
- Status: reproducible WSL/Linux toolchain established with human authorization;
  baseline evidence archived and committed to branch `ginux`; no kernel content
  changes. No further gate is authorized.
- Last evidence: `make doctor` exit 0; `make check` exit 0; `make test` exit 2
  at the corrupt-media subtest while the README's supervisor failure did not
  reproduce; `make test-rocky-systemd` exit 0 with an ext4 volume and
  `GINUX_ROCKY_RUNTIME_TIMEOUT=900`; bare-metal Clang syntax check exit 0.
  Logs are in `hdae/plasma/evidence/`.
- Open decisions or limitations: the corrupt-media `make test` failure is
  unresolved and deferred to a later storage/qualification gate; CRLF-to-LF
  working-tree normalization of shell scripts and `profile.tsv` is
  content-neutral and intentionally uncommitted; no kernel changes have been
  made; upstream freeze means no upstream endorsement is claimed.
- Exact next action: stop. Gate 3 and all later gates require explicit human
  authorization before any implementation begins.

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
  with explicit commit and push authorization. Review is required at every gate
  boundary; no batch delegation is authorized.
- Gates 3-22: not authorized; their labels in `PLAN.md` remain proposals.
- The root `hdae/` ledger and its Gate 19-31 closure records are historical and
  remain unchanged by this track.

## Repository notes

- `docs/decisions/0004-hybrid-native-desktop.md` records the accepted hybrid
  architecture for this track and preserves the invariants of decision 0003.
- `hdae/plasma/gates-todo/`, `gates-done/`, and `gates-deferred/` are initially
  empty lifecycle directories.
- Gate positions in `PLAN.md` are proposals; the authoritative gate ledger is
  the filesystem under `hdae/plasma/gates-*/` once gate files exist.
