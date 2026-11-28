# Gate 1: Independent KDE Plasma track charter

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

## Goal

A durable, independent project record exists for continuing the original
standalone Ginux kernel toward KDE Plasma 6, with the human's hybrid native
architecture decision recorded and the legacy HDAE records preserved unchanged.

## Approved scope

- Create `hdae/plasma/PROJECT.md`, `ARCHITECTURE.md`, `PLAN.md`, `STATUS.md`.
- Create the three empty lifecycle directories `gates-todo/`, `gates-done/`,
  `gates-deferred/`.
- Create `docs/decisions/0004-hybrid-native-desktop.md` recording the accepted
  hybrid native architecture with Wayland interoperability.
- Leave the root `hdae/` ledger and all historical gate files untouched.

## Non-goals

- Toolchain installation or environment changes (Gate 2).
- Kernel code, ABI, or graphics implementation.
- Commits, pushes, or pull requests (not authorized).
- Gate records other than the authorized Gates 1 and 2.

## Completed work

- [x] `hdae/plasma/PROJECT.md`: intent, users, scope, non-goals, success criteria,
      and human architectural decision.
- [x] `hdae/plasma/ARCHITECTURE.md`: layering, invariants, and open decisions;
      preserves ADR 0003 invariants.
- [x] `hdae/plasma/PLAN.md`: 22-gate proposed map, dependencies, verification
      conventions, coverage review, and checkpoint policy.
- [x] `hdae/plasma/STATUS.md`: recovery checkpoint with active skill, skill path,
      branch, base commit, open decisions, and exact next action.
- [x] Empty lifecycle directories with `.gitkeep` files.
- [x] `docs/decisions/0004-hybrid-native-desktop.md`.
- [x] Authorization matrix presented to and approved by the human; Gates 1 and 2
      authorized with checkpoint review at every gate.

## Remaining work

- [x] Human checkpoint acceptance of this gate (2026-11-28).
- [x] Explicit commit authorization granted by the human (2026-11-28).
- [x] No corrections were requested to the gate map at review.

## Acceptance criteria

- All five control documents and three lifecycle directories exist.
- ADR 0004 records native ownership, native Qt integration, Wayland
  interoperability, software-first rendering, and minimal upstream divergence.
- No tracked file under the legacy root `hdae/` is modified.
- No trailing whitespace or formatting defects in the new files.
- No commits or pushes occurred.

## Verification plan

- `git status --short` -> only untracked `docs/decisions/0004-hybrid-native-desktop.md`
  and `hdae/plasma/`; no modified tracked files.
- `git diff --name-only` -> empty output.
- `git diff --check` -> exit status 0, no output.
- `git diff HEAD -- hdae/PROJECT.md hdae/PLAN.md hdae/STATUS.md hdae/ARCHITECTURE.md`
  -> empty output (legacy records unchanged).
- `Get-ChildItem -Path hdae\plasma -Recurse -File` -> seven files listed.
- `Select-String -Pattern '[ \t]+$'` over all new Markdown files -> no matches.

## Evidence

- `git status --short` -> `?? docs/decisions/0004-hybrid-native-desktop.md`,
  `?? hdae/plasma/`.
- `git diff --name-only` -> no output; `git diff --check` -> no output.
- `Get-ChildItem -Path hdae\plasma -Recurse -File` -> `ARCHITECTURE.md`, `PLAN.md`,
  `PROJECT.md`, `STATUS.md`, and three `.gitkeep` files.
- Trailing-whitespace check over all five new Markdown files -> no matches.
- Gate 1 and Gate 2 authorized 2026-11-27; review policy: checkpoint at every
  gate; environment changes reported already made by the human (LLVM installed
  via `winget install LLVM.LLVM`; WSL reported installed), to be verified in Gate 2.

## Decisions and limitations

- The upstream Ginux project froze standalone-kernel development; this track is
  an independent fork and claims no upstream endorsement.
- ADR 0004 preserves ADR 0003's controller trust invariants; it does not move
  management authority into a Linux domain.
- Gate 1 is technically passed but remains in `gates-todo/` until checkpoint
  acceptance and commit authorization.
- No commit was made: the human restricted commits pending explicit authorization.

## Delivery strategy

- Working branch: `ginux` in `nexustribarixa-redaamakrane/ginux`.
- Intended base: none; this branch is the independent line.
- Pull request: not intended toward upstream Ginux.
- Planned commits: one coherent `docs(plasma): establish independent KDE Plasma track`
  commit, only when authorized.
- Actual commits: the charter commit on branch `ginux` (see git log).

## Review policy and outcome

Checkpoint, authorized by the human on 2026-11-27 together with Gate 2. The
human accepted the gate and explicitly authorized the charter commit on
2026-11-28. Outcome: passed and accepted; gate closed under checkpoint review.
