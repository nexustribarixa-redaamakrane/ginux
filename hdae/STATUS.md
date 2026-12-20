# HDAE Status

## Recovery checkpoint

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md` (symlink to
  `.hdae/skills/hdae-development/SKILL.md`)
- Reload after context shift: required
- Active project: Ginux native distro — AArch64 port tranche
- Branch: `main`; pushes only to the independent fork
  `https://github.com/nexustribarixa-redaamakrane/ginux.git` (`fork/main`),
  never to upstream `origin` (`gmkurtzer/ginux`).
- Active gate: Gate 100 (native graphics service at EL0) — passed, committed
  `80554199` and pushed. Next gate: Gate 101 (a device-driving service, or
  the graphics `VALIDATE_DEVICES` path) pending.
- Status: AArch64 port in delegated continuation, one QEMU-verified gate at a
  time; x86_64 build and kernel check are green again; HDAE control plane
  reconciled in `4441d750`.
- Last evidence: x86 `cargo build -p ginux-boot --target x86_64-unknown-uefi`
  and `cargo check -p ginux-kernel --target x86_64-unknown-none` both pass with
  zero errors; `tests/qemu/aarch64-smoke.sh` passes on GICv2 and GICv3 with
  the Gate 95–99 ABI markers (`lseek+readv`, `writev`, `sleep`, `pread64`,
  `pwrite`) and the Gate 100 marker
  (`ginux: aarch64 native graphics service exit=0`).
- Open decisions or limitations: uncommitted native-distro tranche (gates
  47–66, 21 modified files) awaits human review; `make check`'s clippy
  `-D warnings` gate is broken by long-standing errors across many committed
  files; SMP under EL2-hosted firmware is blocked by firmware ownership of
  the PSCI conduit.
- Exact next action: implement Gate 101 — run the graphics service in
  `VALIDATE_DEVICES` mode on AArch64 (real display/input native-gate ops,
  seeded input events, V1 boot record) with QEMU markers, or the next smallest
  device-driving service step; verify with the full QEMU smoke, commit and push
  to `fork/main`.

## Governing outcome

Ginux is a full native distro: its own kernel and base system (BSD-style host
PID 1 `init`, rc/runlevels, native services, base tools) with no GNU/Linux
host userland required. Linux containers/Rocky are a compatibility profile,
not the product benchmark. ADR 0005 is the authoritative decision. The
AArch64 port must reach a QEMU-verified ~99% before the loongarch64 port
begins.

## Native distro pivot (2026-12-07)

- Human direction: Ginux becomes a full native distro (own kernel + base
  system, no GNU/Linux host userland). The embedded controller is promoted to
  BSD-style host PID 1 `init`; host software targets the native ABI; Linux
  containers/Rocky are demoted to a compatibility profile. Recorded in ADR
  0005.
- Gates 47–66 implemented under delegated continuation (human capped this
  tranche at Gate 66) and QEMU-verified; the source edits remain uncommitted
  in the working tree and await human review. This does not displace the
  historical Gate 46 track; the two are separate.
- Delegated continuation per human direction: gates are created, implemented
  and continued from without checkpoint stops.
- Known caveats: boot.sh + Rocky gates still need a Linux re-run; `make
  stack-symbols` regeneration pending (Linux PDB tooling); controller
  relocation cap now 192 (179 used).

## AArch64 port tranche (gates 67–98)

- Separate cfg-gated port under `kernel/src/arch/aarch64/`; x86_64 stays
  intact. Real QEMU end-to-end proof only — no stubs, simulations or
  compile-only claims.
- Verified: UEFI boot, MMU with W^X write-fault proof and stack guard pages,
  GICv2/GICv3 + ITS LPI + MSI-X, PCIe ECAM enumeration, virtio-mmio/pci
  (rng/blk/net with ARP/ICMP/DHCP/multi-segment TCP), FAT12/16/32, Linux
  ELF64 loader and ABI subset, native `svc #0x80` gate, measured-root spawn
  with nesting, AP-safe weighted scheduler, EL2→EL1 validation, controller
  /init at EL0 to an interactive shell.
- Recent gates: 92 weighted priorities, 93 general PCI enumeration, 94
  multi-segment TCP, 95 `lseek`/`readv`/`writev`, 96 x86 cfg guards, 97
  `nanosleep`/`clock_nanosleep`, 98 x86 boot build. All committed and pushed.
- `docs/AARCH64-PORT.md` holds the detailed verified status and limitations.

## Confirmed review policy

- Gates 20–31: delegated closure / human visual acceptance (historical
  controller-desktop track, closed).
- Gates 47–66: delegated continuation per human direction; source edits still
  awaiting human review before commit.
- Gates 67–98: delegated continuation — each gate implemented, QEMU-verified,
  committed and pushed without a checkpoint stop. Continue in this mode until
  the human calls the AArch64 port ~99%, then start loongarch64.

## Repository notes

- Gates 1–18 and the inserted sub-gates remain locked historical records;
  unrelated open gates are preserved unchanged.
- `hdae/gates-todo/` is the authoritative execution ledger; filename prefixes
  are execution positions. This file is the resumable checkpoint, not a gate
  index.
