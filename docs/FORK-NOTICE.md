# Fork notice: independent continuation of the standalone Ginux kernel

## Scope of this repository

This repository, and specifically the `ginux` branch, is an **independent
continuation of the original standalone Ginux kernel**. It is maintained by
`nexustribarixa-redaamakrane` in the fork
`nexustribarixa-redaamakrane/ginux`.

It is **not** the current upstream Ginux project, and it is **not** endorsed,
maintained, or affiliated with Gregory M. Kurtzer (`gmkurtzer`) or the upstream
Ginux maintainers.

## What upstream Ginux says

The upstream project lives at <https://github.com/gmkurtzer/ginux>. Its current
README states:

> **Ginux is a configurable userspace kernel for isolated Linux compatibility
> instances.** It runs as an ordinary Linux process and places an explicit,
> versioned contract between managed workloads and the host kernel.

Upstream also states that the earlier independent kernel phase is complete:

> Ginux began as an independent Rust kernel that booted directly through UEFI
> and ran a Rocky Linux 10 userspace. That research phase is complete. Its
> final source is permanently preserved on the
> [`bootable-kernel`](https://github.com/gmkurtzer/ginux/tree/bootable-kernel)
> branch and at the
> [`bootable-kernel-final`](https://github.com/gmkurtzer/ginux/tree/bootable-kernel-final)
> tag. Active development now continues here as a userspace kernel.

In short: **gmkurtzer stopped developing the standalone kernel and turned Ginux
into a userspace-kernel architecture that runs on Linux.** That is the actual,
current upstream Ginux project.

## What this branch is

This branch starts at the final standalone-kernel checkpoint, commit
`4d4a53bbcc09b16e56aa5eb671ac815f16f2b82f` (upstream tag
`bootable-kernel-final`), and deliberately continues the **original genuine
kernel** direction instead of the upstream userspace pivot.

Its long-term objective is to run **KDE Plasma 6 natively on Ginux** by adding
native Ginux graphics, display and input infrastructure, native Qt platform
integration, Wayland interoperability, and the required kernel interfaces.
The charter and roadmap are in
[`hdae/plasma/PROJECT.md`](../hdae/plasma/PROJECT.md) and
[`hdae/plasma/PLAN.md`](../hdae/plasma/PLAN.md).

This is a research fork. It is not a replacement for Linux, not a production
operating system, and not a claim of upstream approval.

## How to read names in this repository

- **"Ginux"** in the historical kernel documentation means the original
  independent, UEFI-booting x86-64 kernel lineage preserved at
  `bootable-kernel-final`.
- **"Upstream Ginux"** or **"current Ginux"** means the userspace-kernel project
  at <https://github.com/gmkurtzer/ginux>.
- **"This fork"** or **"this branch"** means the independent continuation in
  `nexustribarixa-redaamakrane/ginux` on branch `ginux`.

No statement in this repository should be read as a claim that this fork is the
actual current Ginux kernel or that upstream endorses it. For authoritative
information about upstream Ginux and its userspace architecture, consult
<https://github.com/gmkurtzer/ginux>.
