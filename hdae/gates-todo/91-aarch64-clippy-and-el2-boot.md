# Gate 91: AArch64 clippy cleanup and EL2 boot attempt

## Completed work

- [x] Fixed the AArch64 clippy diagnostics in the port's own code:
  redundant `unsafe` blocks, an `OR` pattern rewritten as a range, manual
  range checks, a redundant cast in `paging.rs`, redundant `u64` casts in
  `gic.rs`, and needless parentheses in `architecture.rs`.
  `cargo clippy -p ginux-kernel --target aarch64-unknown-none-softfloat`
  now reports nothing for these sites (the remaining warnings are
  pre-existing dead-code/unused items from the bring-up scaffolding).

## EL2 boot attempt (not passing)

- Booting the same image with `-machine virt,virtualization=on` enters at
  EL2 and the `ginux_aarch64_drop_to_el1` trampoline does switch to EL1
  (`dbg-entry-el=2`, `dbg-post-install-el=1`).
- It then faults with an alignment data abort (`esr=0x96000021`). Symbolized
  with llvm-objdump (image base `0xBB4E0000`): the faulting instruction is
  `ldr x1, [sp, #0xe88]` at VMA `0x1400162cc`, so **SP itself is corrupted**
  to about `0xD716A` right after `bl 0x140047430` returns inside a function
  with a large dynamic stack frame.
- Next leads: what `0x140047430` does and whether the dynamic `SP` alignment
  in that frame interacts with the EL2->EL1 stack-bank switch.
- Recorded as a known limitation; normal EL1 (AAVMF) boot is unaffected.

## Evidence

- `cargo clippy -p ginux-kernel --target aarch64-unknown-none-softfloat`:
  no diagnostics at the port's own sites.
- EL2 serial log: `build/qemu-aarch64/el2-serial.log`.
- Normal AArch64 smoke (GICv2/GICv3).
