# HDAE Plasma Track Status

## Recovery checkpoint

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md` (discovery symlink to
  `.hdae/skills/hdae-development/SKILL.md`; load the full canonical file)
- Reload after context shift: required
- Active track: independent standalone-kernel KDE Plasma 6 track
- Track root: `hdae/plasma/`
- Branch: `ginux` in `nexustribarixa-redaamakrane/ginux` (fork)
- Base commit: `4d4a53bbcc09b16e56aa5eb671ac815f16f2b82f` (`bootable-kernel-final`)
- Active gate: Gate 2, `gates-todo/2-toolchain-baseline.md` — authorized and
  now active. Gate 1 was accepted and closed on 2026-11-28.
- Status: charter committed with explicit human authorization. Gate 2 has not
  yet produced evidence. No kernel changes have been made.
- Last evidence: Gate 1 verification (`git status --short` showed only the new
  track and ADR; `git diff --name-only` and `git diff --check` clean; seven
  track files; no trailing whitespace). Human accepted Gate 1 and authorized
  its commit on 2026-11-28.
- Open decisions or limitations: the human reports LLVM 23.1.6 installed via
  winget and WSL installed; Gate 2 must verify both in the POSIX environment;
  the README (`make test` recorded failure) and legacy `hdae/STATUS.md`
  (claimed full pass) conflict and must be settled by fresh evidence in Gate 2;
  upstream freeze means no upstream endorsement is claimed.
- Exact next action: verify WSL/Clang, run `make doctor`, `make check`,
  `make test`, and `make test-rocky-systemd`, archive evidence, resolve the
  baseline conflict, and stop for Gate 2 checkpoint review.

## Governing outcome

Ginux remains an independent kernel with its own native graphics, display, and
input infrastructure. Qt receives native platform integration where
appropriate, upstream KDE components stay compatible with minimal divergence,
and Wayland interoperability is supported. KDE Plasma 6 on Ginux is the
ultimate milestone, reached only through genuine implementations and evidence.

## Confirmed review policy

- Gate 1: checkpoint, authorized 2026-11-27, accepted and closed 2026-11-28
  with explicit commit authorization.
- Gate 2: checkpoint, authorized 2026-11-27, now active. Review is required at
  every gate boundary; no batch delegation is authorized.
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
