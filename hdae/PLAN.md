# Native Distro Plan

## Authoritative state

- `hdae/gates-todo/` is the execution ledger; filenames are execution
  positions. `hdae/STATUS.md` is the resumable checkpoint. Product intent is
  in `hdae/PROJECT.md`; the architecture is in `ARCHITECTURE.md` and ADR 0005.
- Do not treat controller-desktop-era `PROJECT.md`/`PLAN.md` language as
  current; that work is closed history (Gates 19–31).

## Delivery strategy

- Branch: `main`. Push only to the independent fork
  `https://github.com/nexustribarixa-redaamakrane/ginux.git` (`fork/main`);
  never to upstream `origin`.
- Coherent commits at gate boundaries; no force-push or history rewriting.
- No push without current user authorization; the standing authorization in
  this tranche covers `fork/main` only.

## Gate map (current)

| Range | Purpose | Status |
|---|---|---|
| 1–18 | Kernel/compat/QEMU foundation (incl. inserted sub-gates) | Historical, locked |
| 19–31 | Native controller desktop | Closed (delegated + human visual acceptance) |
| 46 | Kernel TCP monotonic clock (issue #71) | Historical checkpoint, separate |
| 47–66 | Native distro: host init PID 1, base tools, spawn ABI, runlevels, shell | Implemented + QEMU-verified; source edits uncommitted, awaiting review |
| 67–94 | AArch64 port: boot/MMU/GIC/ITS/PCIe/virtio/network/ABI/init/spawn/scheduler/EL2/TCP | Committed + pushed |
| 95 | AArch64 `lseek`/`readv`/`writev` ABI | Committed `55417250` |
| 96 | x86 cfg guards for AArch64 spawn helpers | Committed `344fdca2`, `46288946` |
| 97 | AArch64 `nanosleep`/`clock_nanosleep` ABI | Committed `3cdc98bf` |
| 98 | x86_64 UEFI boot build (scalar crypto backends) | Committed `9e28e034` |
| 99+ | AArch64 remaining tail, then loongarch64 | Planned |

## Execution policy

- Human direction is delegated continuation: create, implement, verify,
  commit and push one QEMU-verified gate at a time without checkpoint stops.
- A gate passes only with fresh evidence for every criterion; technical
  passage alone leaves it in `gates-todo/`.
- Stop for a genuine clarification, a failed dependency, a material scope or
  architecture change, or any action outside `fork/main`.

## Remaining AArch64 tail (one gate at a time)

1. Finish positional I/O (`pread64`/`pwrite64`), file metadata and broader
   Linux ABI (signals, futex, sockets, fuller process model).
2. Execute the native services (volume/network/protocol/graphics) with real
   device records.
3. Run the real controller/init as PID 1 in the normal boot flow (remaining
   x86 address-space/domain lifecycle machinery).
4. Add dynamic priorities (`nice`/`setpriority`) and integrate EL0 threads
   into the shared run queue.
5. Discover the PSCI conduit from DT/ACPI for SMP under EL2-hosted firmware.
6. After the human calls AArch64 ~99%, begin the loongarch64 port.

## Coverage

- Function/failure paths: gates 67–98 and the remaining tail above.
- Deterministic tests and regressions: `tests/qemu/aarch64-smoke.sh`
  (GICv2/GICv3), x86 build + kernel check, per-gate QEMU markers.
- Documentation: `docs/AARCH64-PORT.md`, ADR 0005, this control plane.
- Compatibility: Linux ABI profile; x86_64 baseline preserved.
- Operational/security: measured root, capability gates, W^X, guard pages;
  no cross-domain display/input leakage (historical Gate 23/29).
