# Gate 67: AArch64 native-distro port inventory and EL0 native entry

## Scope

Port the Gate 47-66 native-distro tranche to AArch64. This gate records the
inventory and implements the first slice: the native EL0 ABI gate
(`svc #0x80`) with discovery/descriptor/console-write/exit, proven by a native
tool running at EL0 in QEMU virt.

## Inventory (spawn/init path vs AArch64 implementations)

| Contract | x86_64 implementation | AArch64 today |
| --- | --- | --- |
| `activate_user_root` | real TTBR/CR3 switch | stub `false` (`cpu.rs`) |
| `execute_native_auxiliary` | `enter_user` + FS base | empty |
| `execute_native_controller` | `enter_user` + controller slots | empty |
| `resume_native_controller` | scheduler context resume | `false` |
| `take/complete_tool_spawn` | runtime spawn slots | `None` / no-op |
| domain-control trap | `container_control` + MANAGE | absent |
| native ABI gate | `int 0x80` `dispatch_charged_call` | absent (only Linux `svc #0`) |
| base tools | x86 asm (`rbx` record, `int 0x80`) | not portable |
| host init managed loop | x86 `kernel_main` | AArch64 `kernel_main` is a bring-up demo that never runs the controller |

## Decision

- Reuse the existing AArch64 EL0 entry (`ginux_aarch64_enter_el0`) and extend it
  with a native variant that passes the boot record in `x19`; tools use
  `svc #0x80` with the operation in `x8` and arguments in `x0..x3`.
- The Linux gate stays `svc #0`, so the SVC immediate selects the ABI.
- Spawn/init gates depend on the AArch64 domain/address-space port (the
  managed controller loop, per-domain roots, scheduler lifecycle suspend).
  Those are recorded as follow-on gates; this gate proves the native ABI slice
  that does not depend on them.

## Completed work

- [x] Inventory recorded (table above) and the ABI-selection decision made:
  `svc #0x80` is the native gate, `svc #0` stays the Linux gate, and the boot
  record arrives in `x19`.
- [x] AArch64 native gate implemented (`cpu/native.rs`): discovery word,
  `NativeControlDescriptorV4`, capability-checked console write, and exit
  through the kernel return path.
- [x] EL0 entry extended with a native variant (`enter_el0_native`) that
  preserves `x19` as the boot record; `linux_syscall::return_to_kernel` is
  shared by the Linux and native exit paths.
- [x] Checked-in native tool fixture
  (`tests/aarch64/userspace/native-echo.rs`, built to `native-echo.elf`) that
  validates the boot record, discovery, descriptor, prints through the console
  capability, and exits 0.
- [x] QEMU smoke loads `NATIVE.ELF` from the FAT disk and asserts
  `native-echo: native hello` and `ginux: aarch64 native exit=0`.

## Evidence (this gate)

- `tests/qemu/aarch64-smoke.sh`: GICv2 PASS and GICv3 PASS with the native
  markers above (full run log: all prior milestones still pass).
- `cargo check -p ginux-kernel --target x86_64-unknown-none`: pass.
- `cargo clippy -p ginux-kernel --target aarch64-unknown-none-softfloat`:
  no diagnostics in the ported files (`native.rs`, `pcie.rs`, `pci.rs`,
  `user_elf.rs`); the crate's pre-existing warning set is unchanged.

## Follow-on gates

- 68: AArch64 spawn slots + deferred spawn + managed-loop integration.
- 69: Port base-* tools and the controller/init payload to the AArch64 native
  ABI (asm abstraction in each tool).
- 70: Host init PID 1 + rc/runlevels on AArch64.
- 71: Shell delegation and the AArch64 init probe.
