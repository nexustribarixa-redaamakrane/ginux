# Ginux KDE Plasma Plan

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

## Delivery strategy

- Track root: `hdae/plasma/` (independent of the legacy root `hdae/` ledger).
- Working branch: `ginux` in the fork
  `nexustribarixa-redaamakrane/ginux`; base `4d4a53bb` (`bootable-kernel-final`).
- Intended base: none. This branch is the independent line itself.
- Pull request: not intended toward upstream Ginux. Local commits on this
  branch are the delivery mechanism.
- Push policy: no push without current user authorization.
- Commit policy: coherent commits at gate boundaries; no commit has been made
  for this planning session.
- Gate files: created when a gate is approved for execution, using the naming
  `<position>-<slug>.md` inside `gates-todo/`. Proposed gates below are **not
  approved for execution**.

## Proposed gate map

| Gate | Purpose | Depends on | Review |
|---:|---|---|---|
| 1 | Independent track charter and ADR; preserve legacy records | Base checkpoint | Checkpoint |
| 2 | Reproducible toolchain and baseline; resolve `make test` conflict | 1 | Checkpoint |
| 3 | General concurrent process/thread dispatch and blocking waits | 2 | Delegated (proposed) |
| 4 | General futex: multi-waiter, shared keys, requeue, PI, waitv>1, robust recovery | 3 | Delegated (proposed) |
| 5 | Coherent file-backed `MAP_SHARED`, page cache, SIGBUS semantics | 3 | Delegated (proposed) |
| 6 | General `poll`/`select`/`epoll` interest sets and blocking waits | 3, 4 | Delegated (proposed) |
| 7 | AF_UNIX named sockets, peer credentials, ancillary data, backlog, netlink | 6 | Checkpoint |
| 8 | Signals: job control, restart, arbitrary thread targeting, pidfd completion | 3 | Delegated (proposed) |
| 9 | ELF loader: static PIE, deep `DT_NEEDED`, relocations, dynamic TLS, NSS, locale | 5 | Checkpoint |
| 10 | Real `/sys` and cgroup v2 ABI | 7, 9 | Checkpoint |
| 11 | Native display/output ABI and live ring-3 compositor service | 2 | Checkpoint |
| 12 | Native input: evdev/libinput-compatible events, absolute pointer, keyboard | 11 | Delegated (proposed) |
| 13 | Real buffer sharing: SHM fd, then dmabuf/GBM, cross-process zero-copy | 11, 12 | Checkpoint |
| 14 | Software GL: Mesa EGL/GLES with llvmpipe over Ginux buffers | 13 | Checkpoint |
| 15 | Accelerated rendering: virtio-gpu virgl/venus with IOMMU-bounded scanout | 14 | Checkpoint |
| 16 | Qt native Ginux platform integration (minimal upstream divergence) | 14 | Checkpoint |
| 17 | Wayland wire interoperability for upstream KDE components | 14, 16 | Checkpoint |
| 18 | D-Bus system and session bus with peer credentials and policy | 7, 8 | Checkpoint |
| 19 | Upstream KWin and minimal Plasma 6 session on the native backend | 10, 16, 17, 18 | Checkpoint |
| 20 | Full Plasma 6 session: fonts, PipeWire, PolicyKit, NetworkManager | 19 | Checkpoint |
| 21 | Regression, isolation, and security qualification | 20 | Checkpoint |
| 22 | Performance budgets, documentation, and operator workflow | 21 | Checkpoint |

Dependencies are informational until gates are approved and their files record
the final acceptance criteria and verification commands.

## Stage summary

- **A (1-2): foundation.** Charter, architecture decision, toolchain and a
  truthful baseline. Gate 2 must settle the conflict between `README.md:395-398`
  (recorded `make test` failure) and `hdae/STATUS.md:14-16` (claimed pass).
- **B (3-10): Linux ABI.** The bulk of the work. Almost every Qt/KDE interface
  is currently Partial, not Complete. Promotion to Complete requires positive,
  negative, lifecycle, cleanup, and concurrency evidence per the compatibility
  ledger's own rules.
- **C (11-15): native graphics/input.** Replace boot-time model probes with a
  real display/input/buffer stack; software GL first, acceleration later.
- **D (16-20): desktop.** Native Qt integration, Wayland interoperability,
  D-Bus, KWin, and Plasma with minimal divergence.
- **E (21-22): qualification.** Regression, security, performance, and docs.

## Verification conventions

- Every acceptance criterion maps to a deterministic command, a conformance
  binary, or a reproducible QEMU procedure with an expected result.
- Existing gates (`make check`, `make test`, `make test-alpine`,
  `make test-rocky-shell`, `make test-rocky-systemd`, `make test-smp`,
  `make test-controller-desktop-*`) are regression baselines, not substitutes
  for new evidence.
- Subjective visual acceptance remains human-reviewed and is recorded as such.
- New evidence is stored beside gate records or in a track-owned evidence path;
  claims cite command, environment, observation, and status.

## Coverage review

- **Function and failure paths:** gates 3-10, 11-15, 16-20; failure and
  recovery criteria are mandatory in each gate.
- **Tests and regressions:** every gate; consolidated by gates 21-22.
- **User workflows:** native controller/desktop at 11, 16, 19, 20, 22.
- **Documentation:** gate 1 charter/ADR; gate 22 operator docs.
- **Compatibility/migration:** gates 3-10 (Linux ABI), 17 (Wayland), 19-20
  (upstream KDE); no state migration is in scope for this track.
- **Deployment and recovery:** native image and boot flow are inherited from
  the frozen kernel; display/compositor recovery is gated at 11 and 21.
- **Performance and security:** gates 13-15, 21, 22; IOMMU, capability, and
  generation invariants are non-negotiable.
- **Privacy:** no user data migration; display/input isolation is covered by
  gates 11-13 and 21.

## Checkpoint policy

No batch is authorized. Review policy labels above are proposals only. A human
must confirm which gates may run as a batch and which require individual review
before any gate file is created or implementation begins.
