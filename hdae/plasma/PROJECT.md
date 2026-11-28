# Ginux KDE Plasma Track

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

## Status

Charter drafted 2026-11-27 on branch `ginux` at base commit
`4d4a53bbcc09b16e56aa5eb671ac815f16f2b82f` (`bootable-kernel-final`).
This is an **independent continuation of the original standalone Ginux
kernel**. It is not the upstream Ginux direction and claims no upstream
endorsement. The upstream project froze standalone-kernel development and
pivoted to a userspace kernel (`README.md:3-15`, `108-147`).

## Purpose

Advance the original independent Ginux kernel until it can run **KDE Plasma 6**
as a genuine desktop operating system. Preserve the kernel's identity and
architecture; do not replace it with a userspace kernel running on Linux.

## Human architectural decision (2026-11-27)

**Hybrid native Ginux architecture with Wayland compatibility.**

- Ginux owns its own native graphics, display, and input infrastructure. The
  desktop must not permanently depend on a Linux domain for display or input.
- Qt receives native Ginux platform integration where appropriate.
- Upstream KDE components remain compatible with **minimal divergence** from
  upstream; Wayland interoperability is supported.
- First rendering target is **QEMU software rendering**. Hardware acceleration
  is introduced in later stages.

Recorded as `docs/decisions/0004-hybrid-native-desktop.md` and elaborated in
`ARCHITECTURE.md`.

## Intended outcome

- A versioned native Ginux display/input ABI with a real ring-3 compositor, not
  the current boot-time state-machine probes.
- A native Qt platform integration that lets upstream Qt applications run on
  Ginux without a Linux compositor underneath them.
- Wayland wire interoperability so upstream KDE components and tools continue
  to work with minimal divergence.
- A general enough Linux personality in a domain for systemd, D-Bus, and the KDE
  session services that upstream Plasma expects.
- KDE Plasma 6 reaching a usable, interactive desktop on Ginux with evidence
  tied to a named QEMU profile.

## Users

- The operator who boots Ginux directly and uses the native desktop.
- Developers running upstream Qt/KDE applications on Ginux with minimal changes.
- Linux-domain users whose applications interoperate with the native desktop.

## Scope

- Kernel and native ABI: framebuffer/output objects, buffer sharing, input
  events, DMA confinement, software GL and later accelerated GL.
- Linux personality: the ABI gaps documented in `docs/LINUX-COMPATIBILITY.md`
  that Qt, systemd, D-Bus, and KDE session services touch.
- Native compositor and window system service in ring 3.
- Qt platform integration and Wayland interoperability.
- Upstream KDE/Plasma packages and their runtime dependencies.
- Automated QEMU evidence, regression tests, and operator documentation.

## Non-goals

- Pretending compatibility by faking syscalls, surfaces, or rendered frames;
  partial implementations must remain classified Partial in the ledger.
- Weakening the native controller trust boundary or giving a Linux domain host
  management authority (invariants from `docs/decisions/0003-controller-desktop.md`
  remain in force; 0004 only adds a separate display/compositor capability).
- Replacing the CLI controller or making Linux the host kernel.
- Production security, hardware enablement, or a claim of broad Linux
  equivalence beyond what gates demonstrate.
- GPU acceleration in the first rendering stage.

## Success

The track succeeds when a reproducible QEMU gate boots the standalone Ginux
kernel, starts a native Ginux display/input/compositor path, runs upstream KDE
Plasma 6 with minimal divergence, presents a genuinely rendered interactive
desktop, interoperates with Wayland clients, and passes the full regression and
security evidence for the named profile.

## Relationship to existing HDAE records

The root `hdae/` control files and gates 1-46 belong to the historical
controller-desktop and reporter-remediation tracks on other branches. They are
preserved unchanged as historical documentation. This track keeps its own
control plane in `hdae/plasma/`: `PROJECT.md`, `ARCHITECTURE.md`, `PLAN.md`,
`STATUS.md`, and its own `gates-todo/`, `gates-done/`, `gates-deferred/`.
