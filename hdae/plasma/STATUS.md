# HDAE Plasma Track Status

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/main/docs/FORK-NOTICE.md).

## Recovery checkpoint

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md` (discovery symlink to
  `.hdae/skills/hdae-development/SKILL.md`; load the full canonical file)
- Reload after context shift: required
- Active track: independent standalone-kernel KDE Plasma 6 track
- Track root: `hdae/plasma/`
- Branch: `main` in `nexustribarixa-redaamakrane/ginux` (fork)
- Base commit: `4d4a53bbcc09b16e56aa5eb671ac815f16f2b82f` (`bootable-kernel-final`)
- Active gate: none. This is non-gate maintenance. Gates 1-6 are accepted;
  Gates 1-2 and Gates 3-6 are committed and pushed (`540ab171`, `1c3318e1`,
  `58c43fda`, `1277f6c6`).
- Status: post-Gate 6 maintenance plus Gate 4 stack-trace hardening. Real RBP
  stack traces now symbolize from build-time PDB/PE tables embedded in the
  image (`kernel/src/stack_trace.rs`, generated `kernel/src/stack_symbols.rs`,
  `tools/stack-trace/*`). Frame offsets come from CodeView `S_FRAMEPROC`;
  public code symbols are merged with a no-frame-record sentinel; PDB identity
  is verified by GUID/Age. Panics report `#[track_caller]` source for the exact
  call site and print a real traced backtrace. `kernel/src/panic_sites.rs`
  regenerated (345 entries) as fallback/message map. All changes are
  uncommitted.
- Last evidence: panic-probe QEMU/headless (TCG 1cpu/1G) showed
  `source: kernel/src/lib.rs:528`, `#0 kernel_fail lib.rs:4914`,
  `#1 kernel_main lib.rs:223`, `#2 ginux_kernel_stack_entry at ??:0`;
  debugger `sym/regs/bt/sym` resolved real symbols. Canonical
  `make stack-symbols` converged (`.text` sha
  `30619e5f868d1e3fd3763f603c53a30bec3c9797466276f228401948530cfad9`,
  anchor `0x14004c7a7`, 36569 lines / 1917 functions / 94 files);
  `make check` exit 0; `make build` exit 0; `make check-stack-symbols` exit 0.
- Open decisions or limitations: removed scripts render as `?`; PUA conlang
  registry still pending; source-map licensing and Unicode approximations from
  Gates 5/6 stand; public-symbol frames without PDB lines report `??:0`;
  stack-trace symbol tables have no separate disable flag (panic-site map has
  `no-panic-source-map`); no commit/push authorization.
- Exact next action: await explicit commit/push authorization for the
  uncommitted maintenance work on `main`. Do not push to `origin` (gmkurtzer).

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
