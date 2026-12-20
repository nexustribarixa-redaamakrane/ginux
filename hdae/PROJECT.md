# Ginux Native Distro

## Purpose

This fork of Ginux is being developed as a complete native operating system:
its own kernel **and** its own base system, independent of upstream Ginux
(now a userspace kernel running on Linux). The authoritative product decision
is [ADR 0005](../docs/decisions/0005-native-distro-and-host-init.md).

## Intended outcome

- Boot through UEFI directly into the Ginux kernel with an authenticated image
  carrying kernel, boot modules, the init/controller payload and recovery
  support.
- Bring up a usable multiuser system from Ginux's own payloads alone: a
  BSD-style host PID 1 `init` with rc/runlevel sequence, base facilities,
  native services and base tools, plus a console/login path.
- Keep Linux containers/Rocky as a compatibility profile, not the product
  benchmark or a host dependency.
- Present a native ring-3 controller desktop that owns the physical display
  and input seat, with Linux domain desktops as revocable managed surfaces.
  (This historical display work is recorded in Gates 19–31.)
- Port the native-distro tranche to AArch64 with real QEMU-verified behavior,
  while preserving the x86_64 baseline.

## Users

- Operators who configure Ginux devices, networks, storage, domains and
  runlevels from the native console/controller.
- Native Ginux application and service developers.
- Linux container users running an unmodified userspace as a compatibility
  profile.

## Scope

- Kernel: boot, MMU, scheduling, interrupts, PCI/PCIe, virtio, filesystems,
  native and Linux ABI gates.
- Base system: init, rc/runlevels, native services (volume/network/protocol/
  graphics), base tools, measured root and spawn ABI.
- Native controller desktop (historical Gates 19–31).
- Architecture ports: x86_64 baseline and the cfg-gated AArch64 port; the
  LoongArch64 port follows after AArch64 reaches ~99%.

## Non-goals

- Depending on GNU/Linux userland, glibc or GNU packages on the host.
- Treating Rocky/Linux containers as the host product benchmark.
- GPU acceleration, DRM/KMS, or direct PCI GPU passthrough for the controller.
- Stub, simulated or compile-only "verification"; every port claim needs
  QEMU end-to-end evidence.
- Pushing to upstream `origin` (`gmkurtzer/ginux`).

## Success

- Ginux boots to a multiuser native system with PID 1 `init` and passes its
  deterministic QEMU suites on x86_64 and AArch64 (GICv2 and GICv3).
- The AArch64 port reaches the human's ~99% bar with no silent x86_64
  regression, after which the LoongArch64 port begins.
