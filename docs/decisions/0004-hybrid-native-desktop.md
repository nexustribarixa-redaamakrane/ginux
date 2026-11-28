# ADR 0004: Hybrid native Ginux desktop with Wayland interoperability

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

**Status:** Accepted for the independent KDE Plasma track on branch `ginux`
(base `4d4a53bbcc09b16e56aa5eb671ac815f16f2b82f`). Does not modify upstream
direction or supersede this ADR for other branches.

## Context

The frozen standalone kernel has a real but narrow display path: one UEFI GOP
framebuffer with software pixel writes and raw PS/2 keyboard/mouse input
(`kernel/src/controller_devices.rs`). The `display-protocol`, `windowing`,
`domain-display`, `wayland-domain`, `domain-presentation`, and
`desktop-recovery` crates are `no_std` contract state machines exercised by
boot probes, not a live compositor or Wayland implementation. There is no
DRM/KMS, GBM, EGL/OpenGL, Mesa, virtio-gpu, evdev/libinput, X11, dmabuf, or GPU
acceleration. The Linux ABI ledger classifies nearly all relevant interfaces as
Partial; `/sys` and cgroups are Missing.

ADR 0003 deliberately rejected putting Wayland in the host controller and
treating the Linux desktop as the controller. Those invariants protected the
native management boundary and remain in force.

The objective of this track is KDE Plasma 6 on the original standalone kernel,
with minimal divergence from upstream and no superficial compatibility fakes.

## Decision

Adopt a **hybrid native Ginux architecture with Wayland compatibility**:

1. Ginux owns native graphics, display, and input infrastructure. The desktop
   must not permanently depend on a Linux domain for display, compositing, or
   input.
2. A real ring-3 Ginux compositor replaces the current boot-time model probes.
   The native display/input ABI is versioned, capability-gated, and
   conformance-tested before KDE depends on it.
3. Qt receives native Ginux platform integration where appropriate, kept in a
   platform/backend layer so upstream Qt and KDE behaviour is preserved.
4. Wayland wire interoperability is implemented so upstream KDE components and
   tools continue to work; a Linux domain remains available for workloads that
   are least divergent there, but is not the permanent host of the desktop.
5. Rendering starts with QEMU software rendering (llvmpipe/Mesa over real Ginux
   buffers). virtio-gpu virgl/venus and other acceleration follow in later
   gates with IOMMU-bounded DMA.
6. Linux ABI work is driven by genuine conformance gates; Partial stays Partial
   until positive, negative, lifecycle, cleanup, and concurrency evidence
   exists.

## Consequences

- Gains: a native desktop substrate, upstream-compatible Qt/KDE with minimal
  patches, Wayland interoperability, and evidence-bound compatibility claims.
- Costs: a substantially larger engineering programme than the frozen
  prototype; new kernel drivers and native ABI surfaces; Mesa/GL and D-Bus
  integration; a multi-stage gate sequence with no single enablement shortcut.
- The existing controller CLI, domain isolation, and capability invariants are
  regression baselines; weakening them is a gate failure.

## Relationship to ADR 0003

ADR 0003's rejections of (a) Wayland inside the host controller, (b) all graphics
in the kernel, (c) direct physical-device ownership by a focused domain, and
(d) treating the Linux desktop as the controller, remain in force. This ADR adds
a **separate** display/compositor capability outside the management controller
and permits a native Qt integration layer and Wayland wire interoperability. It
does not give any Linux domain host-management authority.

## Rejected alternatives

- Permanent Linux-domain desktop only: violates native ownership and keeps Ginux
  dependent on a Linux host-style display stack.
- X11-first / Plasma 5: grows a legacy ABI surface while KDE's current direction
  is Wayland-first.
- Native Qt plugin only, with no Wayland interoperability: would fork KDE
  components and increase divergence from upstream.
- Faked frames, stub syscalls, or hash-only surfaces: rejected as superficial
  compatibility with no genuine capability.

## Validation

Gates 11-22 in `hdae/plasma/PLAN.md` validate the native display/input ABI,
buffer sharing, software GL, acceleration, Qt integration, Wayland
interoperability, D-Bus, KWin/Plasma, and qualification. Gate 21 explicitly
rechecks the controller trust boundary and domain isolation.
