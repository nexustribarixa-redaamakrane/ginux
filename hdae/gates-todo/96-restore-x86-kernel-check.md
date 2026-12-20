# Gate 96: Restore the x86_64 kernel check

## Goal

Make `cargo check -p ginux-kernel --target x86_64-unknown-none` pass again by
cfg-gating the AArch64-only measured-root spawn helpers in the shared
`kernel/src/lib.rs`, without disturbing the uncommitted native-distro tranche.

## Completed work

- [x] `run_spawn_child` and `run_spawn_child_depth` now carry
      `#[cfg(target_arch = "aarch64")]`; they use `ttbr0_el1`, AArch64 EL0
      frames and AArch64-only modules, and every caller is already behind an
      AArch64 gate.
- [x] x86_64 kernel check: passes with zero errors.
- [x] AArch64 build and GICv2/GICv3 smoke: still pass.

## Evidence

- `cargo check -p ginux-kernel --target x86_64-unknown-none` -> Finished, 0
  errors (previously 18 E0433/E0425/E0422/E0603 errors).
- `cargo build -p ginux-boot --target aarch64-unknown-uefi` -> Finished.
- `tests/qemu/aarch64-smoke.sh` -> gicv2 PASS, gicv3 PASS, overall PASS.

## Remaining

- The uncommitted native-distro tranche (gates 47-66) still carries other
  `lib.rs` edits; this gate deliberately stages only the two added cfg lines.
