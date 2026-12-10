# Gate 72: AArch64 native services, init and measured-root build

## Goal

Make the measured CPIO root contain AArch64 payloads (base tools, native
services, controller/init) and have `make ARCH=aarch64 build` produce a bootable
`BOOTAA64.EFI`.

## Completed work

- [x] Native services ported to the shared `ginux_native_abi::arch::call`:
  `graphics`, `network` (including `registry.rs`), `protocol`, `volume` -
  15 `int 0x80` sites replaced by the shared call.
- [x] `network/registry.rs` `timestamp_counter` uses `cntvct_el0` on AArch64;
  the RDRAND-based `tls_seed` is x86-only and fails closed (`None`) on
  AArch64 rather than weakening TLS entropy.
- [x] All four services build for `aarch64-unknown-none-softfloat`.
- [x] `.cargo/config.toml` strips bare-metal AArch64 payloads: the controller
  ELF drops from 139,304 to 103,880 bytes, under the 128KB embedding cap
  (program headers and relocations are preserved).
- [x] `make ARCH=aarch64 build` completes: manifest generation embeds the
  AArch64 payloads and `build/esp/EFI/BOOT/BOOTAA64.EFI` is produced.
- [x] The regenerated image boots in QEMU: `aarch64-smoke.sh` passes on GICv2;
  GICv3 passes on rerun. One GICv3 run failed only the timing-sensitive EL0
  two-thread preempt demo (`ticks0=1`, exit0=1) - a pre-existing demo flake,
  not a payload-build regression; everything else in that run passed.

## Evidence

- `make ARCH=aarch64 build`: `Built build/esp/EFI/BOOT/BOOTAA64.EFI`.
- `cargo build --target aarch64-unknown-none-softfloat` for all nine base tools,
  the four services and the controller: pass.
- `cargo build --target x86_64-unknown-none` for the same packages: pass.

## Remaining

- Running init (PID 1) still requires the managed controller loop and domain
  lifetime on AArch64 (Gate 68).
- The x86_64 `hook`/probe parity run is unchanged.
