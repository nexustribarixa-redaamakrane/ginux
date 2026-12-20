# Gate 98: Restore the x86_64 boot build

## Goal

Make `cargo build -p ginux-boot --target x86_64-unknown-uefi` succeed again by
working around an LLVM codegen failure in two crypto dependencies, and remove
the last x86-only dead-code warning.

## Completed work

- [x] `.cargo/config.toml` forces `sha2_backend="soft"` and
      `curve25519_dalek_backend="serial"` for the two x86_64 targets. rustc
      1.99's LLVM backend errors with "Do not know how to split the result of
      this operator!" on the SIMD code these crate versions generate for
      `x86_64-unknown-uefi`; the scalar backends build cleanly. AArch64 keeps
      its native NEON/SHA backends (separate target sections).
- [x] `published_next_child_prefixed` is cfg-gated to AArch64; its only caller
      is the AArch64 native gate, so the x86 build no longer emits a dead-code
      warning.
- [x] Together with Gate 96's cfg guards, both x86 checks are clean:
      `cargo build -p ginux-boot --target x86_64-unknown-uefi` and
      `cargo check -p ginux-kernel --target x86_64-unknown-none`.

## Evidence

- `cargo build -p ginux-boot --target x86_64-unknown-uefi` -> Finished, 0 errors
  (previously failed in `sha2` and `curve25519-dalek` with an LLVM error).
- `cargo check -p ginux-kernel --target x86_64-unknown-none` -> Finished, 0
  warnings, 0 errors.
- AArch64 build and GICv2/GICv3 smoke: still PASS.

## Remaining

- `make check`'s clippy gate (`-D warnings`) still fails with ~2188 errors
  spread across many long-standing committed files and the uncommitted
  native-distro tranche; that cleanup is out of scope for this gate.
- The scalar backends are a toolchain workaround; a future rustc/LLVM may
  allow removing them.
