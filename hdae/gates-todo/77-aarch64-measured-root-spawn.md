# Gate 77: AArch64 measured-root tool execution

## Goal

Spawn tools from the embedded measured CPIO root (not the FAT disk) on
AArch64, executing them at their `0x200000` link address.

## Completed work

- [x] Initialize the shared frame allocator on AArch64 from the UEFI memory
  map (`memory::initialize`) before publishing the root; the direct map is
  already present.
- [x] Verify and publish the measured root at boot:
  `verify_pinned_image` (the pinned entry set) and `publish_read_only_root`.
- [x] Private tool root (`paging::map_measured_tool`): the tool image is
  copied into a page-aligned buffer and mapped at VA `0x200000` in a user
  root that shares the kernel's identity/direct-map tables.
- [x] `user_elf::load_measured_tool` validates the native tool ELF and copies
  its `PT_LOAD` segments to their link-relative offsets.
- [x] The spawn loop resolves `native/base-echo` from the embedded root,
  activates the tool root, runs the tool at EL0, restores the kernel root and
  completes the request.

## Evidence

- QEMU serial: `ginux: aarch64 memory map initialized`,
  `ginux: aarch64 measured root verified=1 published=1`, `child spawned`,
  `a64-spawn: outcome=1`, `ginux: aarch64 spawn demo OK`.
- `tests/qemu/aarch64-smoke.sh` asserts all of the above on GICv2/GICv3.
- `cargo check -p ginux-kernel --target x86_64-unknown-none`: pass.

## Limitations

- The tool image is mapped EL0-executable as a whole (bring-up W^X relaxation);
  per-segment RO/NX is a follow-on.
- The parent tool still comes from the FAT disk; only spawned children use the
  measured root.
- One spawn level; nested spawn is not exercised.
