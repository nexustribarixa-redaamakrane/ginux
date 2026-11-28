# Ginux KDE Plasma Architecture

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

## Scope and authority

This document is authoritative only for the independent KDE Plasma track on
branch `ginux` at `4d4a53bb`. Root `ARCHITECTURE.md` and `docs/decisions/0001`,
`0002` remain authoritative for the historical kernel architecture.
`docs/decisions/0003-controller-desktop.md` remains authoritative for the
controller trust model; `docs/decisions/0004-hybrid-native-desktop.md` adds the
display/compositor decision for this track without moving management authority
into a Linux domain.

## Starting point (evidence, not aspiration)

- Real: one 1024x768 UEFI GOP framebuffer with direct pixel writes, PS/2
  keyboard and relative mouse via I/O ports, and a software-rendered ring-3
  controller shell (`kernel/src/controller_devices.rs`,
  `control-plane/runtime/src/main.rs`).
- Model only: `display-protocol`, `windowing`, `domain-display`,
  `wayland-domain`, `domain-presentation`, and `desktop-recovery` are `no_std`
  state machines exercised by `services/graphics` boot probes. They have no
  transport, no live compositor, no real pixel buffers, and no Wayland wire
  protocol (`crates/domain-display/src/lib.rs` frames are `content: u64`).
- Absent: DRM/KMS, DRI/GBM, EGL/OpenGL/Mesa, virtio-gpu, evdev/libinput, X11,
  dmabuf, GPU acceleration. `docs/LINUX-COMPATIBILITY.md` classifies nearly all
  relevant Linux interfaces Partial; `/sys` and cgroups are Missing.

## Layering

```text
+-----------------------------------------------------------------------+
| Upstream KDE Plasma 6 / Qt applications (minimal divergence)          |
+-----------------------------------------------------------------------+
| Qt native Ginux platform integration  |  Wayland wire interoperability |
+-----------------------------------------------------------------------+
| Native ring-3 compositor and window system (Ginux display protocol)   |
+-----------------------------------------------------------------------+
| Native display/input ABI: outputs, buffers, damage, seats, events      |
+-----------------------------------------------------------------------+
| Kernel: framebuffer/DRM objects, buffer/fd sharing, input, IOMMU, GL   |
+-----------------------------------------------------------------------+
| UEFI Q35/OVMF + virtio (software first, accelerated devices later)     |
+-----------------------------------------------------------------------+
```

Linux-personality domains remain workload boundaries. They may host upstream
KDE components where that is the least divergent route, but the native desktop
must not depend on a Linux domain permanently.

## Invariants

1. **Native ownership.** Ginux owns display, input, and compositor state. A
   Linux domain is never the host desktop and never receives host-management
   authority through display or input leases.
2. **No ambient authority.** Every buffer, fd, input event, and device access is
   capability-gated and generation-tagged. Revocation precedes reuse.
3. **Real implementation over claimed compatibility.** A surface must carry real
   pixels; a buffer must be a real shared object; a Wayland client must use the
   real wire protocol. State-machine probes are evidence of contracts, never of
   a running desktop.
4. **Versioned ABI.** Native display/input and any compatibility surfaces are
   versioned, bounded, and conformance-tested before KDE depends on them.
5. **Upstream minimal divergence.** Changes to Qt/KDE stay in platform
   integration and backend layers; upstream behaviour is preserved.
6. **Regression safety.** Existing Alpine/Rocky/systemd, controller, and
   isolation gates must keep passing; degradation is a gate failure.
7. **Evidence-bound claims.** "KDE Plasma works" means the exact workload,
   QEMU profile, and evidence recorded by a gate.

## Decisions and open questions

- Accepted: hybrid native architecture with Wayland interoperability; software
  rendering first; independent HDAE track preserving legacy records.
- Open: whether KWin runs as the primary compositor on a native Ginux backend or
  a Ginux compositor serves upstream KDE clients over Wayland. Resolve at the
  compositor gate with a prototype and measured evidence.
- Open: exact DRM/GBM strategy and Mesa backend boundary. Resolve after the
  software GL gate.
- Open: whether audio and a full session are gated before or after first Plasma
  desktop evidence. Resolve at the Plasma session gate.
