# Gate 69: AArch64 per-domain user roots and activation

## Goal

Replace the `activate_user_root` stub with a real TTBR0 address-space switch
and prove that two roots isolate the same virtual address, as the first
prerequisite of the domain/address-space port blocking Gates 68/70/71.

## Completed work

- [x] `UserRootSpace` on AArch64: each root owns an L0/L1/L2/L3 path for the
  user window while sharing the kernel identity, direct-map and high-PCIe
  tables (`paging.rs`).
- [x] `paging::activate_user_root(root)`: validates the kernel root or a
  registered user root, writes `TTBR0_EL1`, and performs
  `dsb ishst` / `tlbi vmalle1` / `dsb ish` / `isb`.
- [x] `cpu::activate_user_root` delegates to the paging implementation
  instead of returning `false`.
- [x] Runtime isolation proof: two roots map `0x4400_0000` to different
  physical pages holding distinct values; the kernel reads each value after
  switching and restores the kernel root. QEMU smoke asserts
  `ginux: aarch64 user root isolation OK` on GICv2 and GICv3.

## Evidence

- `tests/qemu/aarch64-smoke.sh`: GICv2 PASS and GICv3 PASS with
  `user root isolation OK`, `spawn slots OK` and the native tool gate.
- `cargo check -p ginux-kernel --target x86_64-unknown-none`: pass.

## Remaining blockers for the managed loop

- `NativeServiceAddressSpace` on AArch64: the shared address-space code still
  uses x86 page-table encodings and requires `validated_user_root_frames`,
  frame allocation and mapping hooks that AArch64 does not implement.
- Scheduler lifecycle suspend/resume for a trap-suspended caller.
- A MANAGE-gated domain-control trap dispatching SPAWN_TOOL/QUERY.
- Running the controller/init payload on AArch64 (Linux-ABI + ioctl surface).
