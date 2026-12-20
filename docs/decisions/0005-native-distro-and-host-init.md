# ADR 0005: Native distro with a BSD-style host init

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/main/docs/FORK-NOTICE.md).

- **Status:** Accepted (human direction, 2026-12-07)
- **Supersedes:** ADR 0002 decision 3 ("no separate initramfs or host root
  filesystem"; host is not a distribution) and the product-benchmark primacy
  in `ARCHITECTURE.md` §1. All other ADR 0002 decisions stand unless they
  conflict with this one.

## Context

Boot-time roles are often stated backwards, so this ADR fixes the sequence
first: UEFI firmware launches the kernel; the kernel initializes, obtains
its root, and launches PID 1. Init does not launch the kernel. Linux and
BSD are the same here — both require a working PID 1 executable after the
root is available and fail (panic/halt) without one. The BSD difference
Ginux adopts is the *shape* of that PID 1: `/sbin/init` bringing the system
up through an ordered rc sequence to multiuser, respawning gettys and
services, and running an ordered shutdown — rather than a distribution's
service manager importing its own userland assumptions.

Today the Ginux kernel directly launches the embedded ring-3 controller
(`ARCHITECTURE.md` §7.2 step 5). That controller is the first host ring-3
process and is already published with host PID 1 by construction
(`domain::publish_controller_process` allocates from `next_host_pid`,
initialized to 1), but it is not an init: there is no PID 1 contract, no
rc/runlevel sequence, no orphan-reaping/respawn policy, and no defined
kernel behavior if it exits. ADR 0002 framed this as deliberate — no host
distribution, Rocky Linux in a container as the acceptance benchmark.

The human direction for this fork is the opposite product shape: Ginux is
a full operating system/distribution — its own kernel **and** its own base
system (init, rc, facilities/services, base tools) — not a kernel plus a
container benchmark, and not dependent on GNU/Linux packages on the host.

## Decision

1. **Full native distro.** Ginux ships kernel + native base system as one
   OS product. The host must boot to a usable multiuser system (console /
   login path, base facilities, native services) from Ginux's own payloads
   alone. No GNU/Linux userland is required on the host.
2. **BSD-style host init, controller-promoted.** The embedded controller is
   promoted to host PID 1 `init`. The kernel creates exactly one initial
   host process — init — with PID 1, parent PID 0, and the boot-authorized
   capability envelope. Init then owns bring-up and lifecycle: ordered rc
   sequence, single-user and multiuser states, service/domain start and
   respawn under policy, orphan lifecycle events (reaping), and ordered
   shutdown/reboot. Domain management remains a facility init supervises,
   not a replacement for init.
3. **Native ABI on the host.** Base tools and host facilities are built
   against the native service/process ABI and Ginux control interfaces.
   The Linux ABI is a container compatibility layer only; host software
   must not need Linux-ABI emulation, glibc, or GNU packages. (The current
   controller internally enters through Linux-numbered syscalls; defining
   the native host process ABI is part of the first implementation gate,
   not a reason to keep the host on the Linux ABI.)
4. **Boot sequence.** One authenticated `GINUX.EFI` still carries kernel,
   boot-required modules, the init/controller payload, and recovery
   support, and is still launched directly by UEFI with no separate
   bootloader. The embedded measured CPIO root remains internal packaging
   for those payloads, not a separately delivered initramfs file. After
   `ExitBootServices()`, the kernel initializes and execs init as PID 1;
   init runs rc to multiuser and starts facilities and optional domains.
5. **Linux containers demoted to compatibility.** Rocky Linux 10 with
   systemd as container PID 1 remains a supported compatibility profile
   and regression target, but it no longer defines the product. The
   primary acceptance benchmark is now native: Ginux boots its own init
   to a usable multiuser base system.
6. **PID 1 failure is fatal and explicit.** If host init exits or faults
   unrecoverably, the kernel must halt on an explicit diagnostic path —
   never silently continue without PID 1, and never fake a working system.

## Consequences

- `ARCHITECTURE.md` §1/§7 are amended: "no conventional host distribution"
  and Rocky-as-product-benchmark are replaced by the native-distro goals.
- New work is required before this is real: PID 1 contract in the kernel,
  rc/runlevel sequencing in init, respawn/reaping policy, a native host
  process ABI, and a native base-userland roadmap (shell/console tools,
  service facilities). Gate 47 (`hdae/gates-todo/47-host-init-pid1.md`)
  scopes the first slice.
- Existing assets carry over: the controller CLI/domain lifecycle, native
  services (volume/network/protocol/graphics), capability envelope, and
  the Linux container path all become facilities under init.
- Security posture is unchanged in kind: init holds only the sealed boot
  envelope's authority, delegated like the controller today; being PID 1
  grants no ambient privilege beyond that envelope.

## Non-goals

- Porting BSD `rc` scripts verbatim, or providing a BSD binary
  compatibility layer.
- Writing the full native base userland in the first gate (shell,
  core utilities, package management are follow-on gates).
- Dropping Linux containers, OCI images, or the Rocky profile.
