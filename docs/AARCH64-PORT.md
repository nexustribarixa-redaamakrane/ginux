# AArch64 Port

This document describes the AArch64 port added to Ginux, following the
Linux-style strategy of keeping architecture-specific code under
`arch/<arch>/`.

## Status

- **x86_64 baseline**: preserved (kernel + boot checks pass).
- **AArch64 checks**: `cargo check` passes for
  `aarch64-unknown-none-softfloat` (kernel) and `aarch64-unknown-uefi` (boot).
- **QEMU virt smoke**: `tests/qemu/aarch64-smoke.sh` passes on GICv2 and GICv3
  (AAVMF, cortex-a57, TCG, SMP=2). Validated markers include kernel entry,
  exception vectors, MMU/paging init, GIC init, timer IRQ, SMP online=2,
  minimal EL0 SVC test, a compiled ELF64 user binary, and idle loop.

## Implemented (bring-up)

- **Boot/entry**: UEFI boot loads kernel image; aarch64 boot is arch-gated
  (skips x86 4GB relocation). Kernel enters `kernel_main` at EL1 under AAVMF.
- **EL2->EL1**: `architecture::install()` includes an EL2->EL1 `eret` trampoline
  (HCR_EL2.RW, CNTHCTL_EL2 timer/counter access, CNTVOFF_EL2, SPSR_EL2 EL1h,
  SP_EL1, ELR_EL2). AAVMF EL1 entry path remains supported.
- **Exceptions/IRQs**: VBAR_EL1 vector table installed; sync/IRQ handlers active.
- **MMU/paging**: TTBR0/TTBR1 identity+direct-map scheme, MAIR/TCR configured,
  2MB L2 blocks for the first 1GB and for 1GB-3GB RAM window, 1GB blocks above
  3GB, plus a second L1 table covering 512GB-1TB. PCIe ECAM and 64-bit BAR
  windows placed above RAM are identity-mapped as device memory on demand
  (`map_identity_device_range`). The kernel image itself is refined to 4KB
  pages from its PE section table: executable sections are read-only and
  executable, writable sections read-write and non-executable, and all other
  image pages read-only and non-executable. UEFI `EFI_MEMORY_XP`/`RO`
  attributes are honored for the coarse non-image blocks. QEMU smoke proves
  the resulting page-table attributes and a real write fault on a read-only
  image page. The direct-map (TTBR1) alias is RW+NX; non-image identity RAM
  still uses coarse 1/2MB blocks.
- **GICv2/GICv3**: distributor/CPU interface (v2) and redistributor/system
  registers (v3) initialized. Per-CPU redistributor stride 0x20000 used for
  SGI/PPI on GICv3. GICv3 runtime validated in QEMU smoke. The ITS command
  queue is functional: MAPC/MAPD/MAPTI/INV/SYNC/INT commands are processed and
  a translated LPI is delivered to and acknowledged by the CPU
  (`ITS LPI OK`). Two virtio-pci MSI-X vectors are programmed to distinct ITS
  event IDs, and both real virtio-blk completion interrupts arrive as LPI
  8193/8194 with interrupt-driven completion (`MSI-X LPI OK`).
- **Timer**: ARM generic virtual timer (PPI 27) initialized at 100 Hz; IRQ
  observed. Scheduler preemption hook wired to the timer IRQ. Bring-up run
  queues validated in QEMU: a 3-thread kernel-thread round robin, a 2-thread
  EL0 round robin with SP_EL0/frame switching (`user preempt OK`, both threads
  observe the other progressing while still looping), and an AP-safe per-CPU
  scheduler (`smp sched OK`) that switches kernel threads on both CPUs under
  an IRQ-masking spin lock and retires them through SVC exit.
- **SMP**: PSCI CPU_ON bring-up for APs, AP MMU enable from BSP kernel root,
  per-CPU GIC/timer init, and SMP online=2 validated in QEMU smoke. The AP
  publishes the online count before its ready flag so the BSP count is exact.
- **Syscall/userspace**: AArch64 SVC handler for `write`, `exit`/`exit_group`,
  `getpid`/`gettid`, `brk`, anonymous `mmap`, `openat`/`read`/`close` backed by
  the FAT disk, `uname`, `clock_gettime` and `getrandom`; a minimal in-kernel
  EL0 SVC smoke test (`AArch64 SVC OK`, exit=0); and a bounded ELF64 loader
  (`cpu/user_elf.rs`) that validates a static AArch64 executable, copies
  `PT_LOAD` segments into a dedicated user window, and builds the Linux startup
  stack (`argc`/`argv`/`envp`/`auxv`). The checked-in test binary
  `tests/aarch64/userspace/hello.elf` (source and linker script alongside it)
  exercises argv/envp, `brk`, `mmap`, `write` and `exit` under QEMU, and
  `tests/aarch64/userspace/abi.elf` opens and reads a file from the FAT disk,
  then calls `uname`, `clock_gettime` and `getrandom`. The kernel
  reads that binary at runtime from a FAT12/16/32 volume (MBR partitions
  included) - it is not embedded in the kernel image. Both transports are
  exercised: `TEST.ELF` comes from the real ESP over virtio-pci (modern
  capabilities, ECAM located through ACPI MCFG), and `PREEMPT.ELF` from a
  virtio-mmio disk. Full Linux AArch64 ABI/userspace runtime is incomplete.

## Known Limitations

- **MSI-X support is minimal**: two vectors on one virtio-pci block device are
  programmed; there is no general vector allocator, masking policy, or
  multi-device MSI-X support.
- **Scheduler is bring-up grade**: the per-CPU round robin is AP-safe and
  preemptive, but it has no priorities, blocking/wait queues, or integration
  of EL0 threads into the shared run queue.
- **EL2 boot**: trampoline exists but EL2 boot is not runtime-validated in smoke.
- **MMU hardening incomplete**: the kernel image has a proven 4KB W^X split,
  but non-image mappings remain coarse, the direct map is RW+NX, and there are
  no stack guard pages.
- **AArch64 Linux ABI/userspace incomplete**: static ELF64 test binaries run
  with a small fd table and a bring-up syscall subset, but there is no full
  process model, dynamic linking, signals, or a general filesystem/VFS.
- **Virtio/PCIe partially validated**: virtio-mmio (rng/blk/net, including ARP
  resolution, a real IPv4/ICMP echo exchange with the QEMU user-network
  gateway, a UDP DHCP discover/offer/request/ack lease, and a TCP
  connect/send/echo exchange with a host echo server) and virtio-pci modern
  transport for block I/O work in smoke, and MSI-X vectors are delivered
  through the ITS, but there is no PCIe device discovery beyond the first
  virtio block function and BAR mappings are coarse 1GB device blocks.
- **x86-named compatibility modules** (`apic`, some PCI assumptions) still exist.

## Layout

- `kernel/src/arch.rs` - architecture gate and `current` alias.
- `kernel/src/arch/x86_64/` - existing x86_64 implementation.
- `kernel/src/arch/aarch64/` - AArch64 implementation:
  - `cpu.rs` + `cpu/*` - CPU/ABI/runtime interfaces, exception vectors, SVC
  - `paging.rs` - TTBR0/TTBR1 MMU setup and mapping helpers
  - `timer.rs` - ARM generic timer
  - `gic.rs` - GICv2/GICv3
  - `smp.rs` - PSCI SMP bring-up
  - `psci.rs` - PSCI HVC calls
  - `uart.rs` - PL011 UART
  - `pcie.rs` - PCIe ECAM enumeration and virtio-pci modern capabilities
  - `fat.rs` - read-only FAT12/16/32 volume reader
  - `acpi.rs`, `pci.rs`, `iommu.rs`, `apic.rs` - platform/compat interfaces

## Build / Run / Test

```sh
# Build
make ARCH=aarch64 build

# Run QEMU virt (AAVMF)
make ARCH=aarch64 run

# Smoke test (GICv2 + GICv3)
make test-aarch64-smoke
```

## Next Steps

1. Extend interrupt-driven completion to virtio-mmio/network queues and add
   MSI-X support for more PCI devices.
2. Extend the AP-safe run queue with priorities, blocking/wait states, and
   EL0 thread integration.
3. Harden MMU: finer-grained page mappings, W^X, UEFI memory attributes, MMIO split.
4. Expand AArch64 Linux ABI/syscall coverage beyond the static ELF64 test binary
   (process model, file descriptors, exceptions/signals, dynamic linking).
5. Validate virtio-mmio/PCI device wiring end-to-end on QEMU virt.
6. Runtime-validate EL2->EL1 path on an EL2 boot configuration.
