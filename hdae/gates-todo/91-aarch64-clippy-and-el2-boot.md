# Gate 91: AArch64 clippy cleanup and EL2 boot attempt

## Completed work

- [x] Fixed the AArch64 clippy diagnostics in the port's own code:
  redundant `unsafe` blocks, an `OR` pattern rewritten as a range, manual
  range checks, a redundant cast in `paging.rs`, redundant `u64` casts in
  `gic.rs`, and needless parentheses in `architecture.rs`.
  `cargo clippy -p ginux-kernel --target aarch64-unknown-none-softfloat`
  now reports nothing for these sites (the remaining warnings are
  pre-existing dead-code/unused items from the bring-up scaffolding).

## EL2 boot attempt (fixed and validated)

- Booting with `-machine virt,gic-version=3,virtualization=on` enters at EL2.
- First fault: an alignment data abort at a 128-bit stack copy (`ldur q0,
  [x8, #0xff]`, FAR = SP + 0xADD8). Root cause: after eret to EL1 the MMU was
  off (EL1 has its own SCTLR), so all memory was Device-nGnRnE where
  unaligned access faults. The normal AAVMF boot inherited firmware's EL1
  MMU and never hit this.
- Fix: `ginux_aarch64_drop_to_el1` now inherits the EL2 address space into
  EL1 (SCTLR/TTBR0/TTBR1/TCR/MAIR/VBAR) before eret, so EL1 runs with the MMU
  on until the kernel installs its own tables.
- Second failure: PSCI `hvc` from EL1 is intercepted by EDK2's EL2 exception
  handler (EC 0x16 ASSERT), because firmware owns the PSCI conduit. Fix:
  record the entry EL (`BOOT_EL`) and skip SMP bring-up when entered at EL2,
  printing `SMP skipped (EL2-hosted boot)`.
- Result: `EL=1`, `SMP online=1`, `bring-up reached idle loop`. The kernel's
  EL2->EL1 path is validated; full SMP under an EL2-hosted firmware needs DT
  PSCI-conduit discovery (follow-on).

## Evidence

- `cargo clippy -p ginux-kernel --target aarch64-unknown-none-softfloat`:
  no diagnostics at the port's own sites.
- EL2 serial log: `build/qemu-aarch64/el2-serial.log`.
- Normal AArch64 smoke (GICv2/GICv3).
