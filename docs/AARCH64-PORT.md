# AArch64 Port

This document describes the AArch64 port added to Ginux, following the
Linux-style strategy of keeping architecture-specific code under
`arch/<arch>/`.

## Status

- **x86_64 baseline**: preserved (kernel + boot check pass).
- **AArch64**: kernel and boot `cargo check` pass for
  `aarch64-unknown-none-softfloat` / `aarch64-unknown-uefi`.
- **Bring-up progress**: aarch64 kernel_main performs basic init (BootInfo
  validation, exception vector install, minimal MMU/TTBR identity+direct map,
  GICv2 init, ARM generic timer init). Boot EFI is arch-gated for aarch64
  (skips x86 4GB relocation path).
- **Still incomplete**: full EL2/EL1 transition handling, robust MMU attributes
  (MMIO split mapping, W^X hardening), GICv3/ITS, PSCI SMP bring-up, AArch64
  exception/syscall ABI, Linux AArch64 userspace ABI, virtio/MMIO device model
  for QEMU virt, and end-to-end QEMU boot validation.

## Layout

- `kernel/src/arch.rs` - architecture gate and `current` alias.
- `kernel/src/arch/x86_64/` - existing x86_64 implementation.
- `kernel/src/arch/aarch64/` - new AArch64 scaffold:
  - `cpu.rs` + `cpu/*` - CPU/ABI/runtime interface stubs
  - `paging.rs` - paging/MMIO interface stubs and constants
  - `timer.rs` - ARM generic timer counter/frequency primitives
  - `smp.rs` - SMP interface stubs
  - `apic.rs` - compatibility stub for x86 APIC-named interfaces
  - `acpi.rs` - platform discovery interface stubs
  - `pci.rs` - virtio/PCI interface stubs
  - `iommu.rs` - IOMMU/SMMU-facing interface stubs
  - `gic.rs` - GIC stub (AArch64-specific)
  - `psci.rs` - PSCI stub (AArch64-specific)
  - `uart.rs` - PL011 UART stub (AArch64-specific)

## Build System

- `rust-toolchain.toml` includes `aarch64-unknown-uefi` and
  `aarch64-unknown-none-softfloat`.
- `Makefile` supports `ARCH=x86_64` (default) and `ARCH=aarch64`.
  - x86_64: `TARGET=x86_64-unknown-uefi`, `KERNEL_TARGET=x86_64-unknown-none`, EFI `BOOTX64.EFI`
  - aarch64: `TARGET=aarch64-unknown-uefi`, `KERNEL_TARGET=aarch64-unknown-none-softfloat`, EFI `BOOTAA64.EFI`

Example:

```sh
make ARCH=aarch64 build
```

## Kernel/Boot Changes

- Core kernel arch references were migrated from `arch::x86_64::*` to
  `arch::current::*` where applicable.
- `kernel/src/lib.rs` has arch-gated kernel entry/stack switch and a minimal
  AArch64 `kernel_main` stub.
- Kernel and boot serial paths are cfg-gated (x86 COM1 / AArch64 PL011 MMIO).
- Boot EFI retains x86-specific relocation/identity-map logic; AArch64 boot
  bring-up requires further work.

## Next Steps

1. Implement real AArch64 boot handoff and early init (EL1/EL2, MMU, vectors).
2. Implement AArch64 paging (TTBR0/TTBR1, MAIR/TCR, W^X, MMIO mapping).
3. Implement GICv2/GICv3 + ARM generic timer interrupt handling.
4. Implement PSCI-based SMP bring-up.
5. Add AArch64 exception/syscall entry and Linux AArch64 ABI support.
6. Replace x86-named compatibility modules (`apic`, x86 PCI assumptions) with
   arch-neutral interfaces where appropriate.
7. Add QEMU `virt` AArch64 boot/run/test targets.
