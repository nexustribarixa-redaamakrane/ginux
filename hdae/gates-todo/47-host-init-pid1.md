# Host PID 1 init (BSD model)

## Source

Human direction, 2026-12-07, recorded in
`docs/decisions/0005-native-distro-and-host-init.md` (ADR 0005): Ginux is a
full native distro; the embedded controller is promoted to host PID 1
`init`; host base system uses the native ABI; Linux containers become a
compatibility profile rather than the product benchmark.

## Goal

Make the existing kernel-launched controller a real BSD-style init: the
kernel creates it as PID 1 under an explicit contract, and init owns
system bring-up (rc sequence), service/domain lifecycle, respawn/reaping,
and shutdown.

## Approved scope (first slice)

- Kernel PID 1 contract: `publish_controller_process` must guarantee host
  PID 1 for init (today it allocates PID 1 only by construction —
  `next_host_pid` starts at 1 and init is the sole publisher), fail closed
  if PID 1 is somehow taken, and emit a boot marker
  (`ginux: host init PID 1` or equivalent) the QEMU harness can assert.
- Init-exit semantics: if PID 1 exits/faults unrecoverably the kernel
  halts on an explicit diagnostic path instead of silently retiring it.
- Init sequencing inside the controller: boot state machine with
  single-user (recovery console only) and multiuser (default) targets;
  ordered facility start (volume, network, protocol, graphics/display,
  domain autostart) in rc order; ordered reverse-order shutdown reusing
  existing host reboot/shutdown operations.
- Lifecycle ownership: init consumes host lifecycle events for its
  services/domains, reaps terminal states, and respawns designated
  facilities under a bounded policy (no tight restart loop).
- Native host process ABI: a written contract (spawn/exec, wait/reap,
  signals, console fds) for host facilities, in `specs/`; implementation
  may stage behind the existing control ABI, but new host code must not
  add Linux-ABI dependencies.
- `ARCHITECTURE.md` §7 boot sequence updated to the ADR 0005 sequence.

## Non-goals

- Full native base userland (shell, core utilities, package manager).
- BSD rc-script compatibility or BSD binary compatibility.
- Removing Linux containers/OCI/Rocky support.
- Changing the capability envelope or signing model.

## Completed work

- [x] Human direction confirmed: controller becomes init; native distro
      primary; native ABI on host (2026-12-07).
- [x] ADR 0005 recorded; architecture vision amended to match.
- [x] Confirmed current state: controller is the first ring-3 process and
      receives host PID 1 by construction, with no init contract around it.

## Remaining work

- [x] Gate alignment review with the human (approved 2026-12-07: implement
      Gate 47 only, stop for review before base-userland work).
- [x] PID 1 guarantee + init-exit halt path in kernel, with QEMU markers.
- [x] Init boot/shutdown state machine (single-user, multiuser, rc order,
      bounded respawn) in the controller.
- [x] Native host process ABI spec (`specs/host/init-v0.md`).
- [x] Regression: verification boot suite (`tests/qemu/boot.sh`) passes;
      controller console harness updated (init commands, ps row) — full
      run on this Windows host blocked by harness path limitations, see
      Evidence. Rocky systemd gate not run (registry pull + Linux harness
      paths); unaffected paths exercised by boot suite.

## Acceptance criteria

- QEMU boot emits the host-init marker and reaches init's multiuser state
  with facilities up and the operator console responsive.
- Host inspection (`ps`-equivalent) reports init as PID 1, parent PID 0.
- Killing a respawn-designated facility results in init restarting it
  (bounded); killing init results in an explicit kernel halt diagnostic,
  not a silent hang or a fake-running system.
- Single-user target boots to the recovery console without starting
  facilities or autostart domains.
- `make check` and `make test` pass; no new Linux-ABI dependency on the
  host path.

## Verification plan

- `make check` -> formatting, lint, architecture, unsafe-inventory checks.
- `make test` (QEMU) -> boot harness asserts host-init marker, PID 1
  inspection record, respawn after facility kill, halt after init kill.
- `make test-rocky-systemd` -> Linux container compatibility unaffected.

## Evidence

- `kernel/src/domain.rs:3196` `publish_controller_process` allocates
  `next_host_pid` (init 1 at `domain.rs:313`); sole host-PID publisher.
- `kernel/src/address_space.rs:7932` publishes the controller process;
  `run_interactive_controller` treats its retirement as a valid return
  (`address_space.rs:7985`) — the init-exit semantics to be replaced.
- `ARCHITECTURE.md` §7.2 step 5 (pre-amendment): kernel transfers to the
  controller with no PID 1 contract.
- Implementation (2026-12-07): PID 1 guarantee in
  `publish_controller_process` (fails closed unless PID 1 is free and
  unheld) + serial marker `ginux: host init PID 1 published`
  (`address_space.rs`); explicit halt line before the existing bounded
  recovery budget exhaustion (`lib.rs` managed loop); controller gains
  `init status|singleuser|multiuser|reboot|shutdown`, boot rc printing
  `rc: multiuser reached`, bounded (3) respawn of failed autostart
  domains, and `ps` now reports PID 1 as `init`.
- Controller relocation count grew to 143 with the init command table:
  `MAX_CONTROLLER_RELOCATIONS`/`MAX_RELOCATIONS` raised 128 -> 160
  (`kernel/src/native_elf.rs`). 256 was tried first and double-faulted
  the verification boot (kernel_main frame growth); 160 verified.
- QEMU (Windows, TCG, direct probe mirroring `tools/qemu/run.sh`):
  boot markers, `ps` row `1 0 R init`, `init status` multiuser ->
  single-user -> multiuser transitions, and clean `shutdown` (rc=0)
  all pass.
- `tests/qemu/boot.sh` (verification-boot image): **Boot test passed**
  (includes new host-init marker assertions).
- `cargo check` + `cargo clippy -D warnings` pass for
  `ginux-controller-runtime` and `ginux-kernel` (x86_64-unknown-none);
  `cargo fmt -p ginux-controller-runtime --check` clean (repo-wide fmt
  has pre-existing diffs on this Windows toolchain).
- `tools/architecture/check.sh`: required-text checks pass; the
  writable-globals inventory sub-check differs only by Windows path
  separators (`kernel\src\...` vs `kernel/src/...`) when run here.
- Drive-by fixes: `Makefile` service targets had lost their
  `$(KERNEL_TARGET)` argument (image could not build at all); restored.
  `tools/qemu/common.sh` gained Windows QEMU/OVMF candidate paths.

## Limitations

- Rocky systemd compatibility gate not run in this Windows environment
  (guest registry pull + Linux harness path assumptions). Re-run on
  Linux before closing the gate.
- `kernel/src/stack_symbols.rs` is stale after kernel changes;
  regenerate on Linux with `make stack-symbols` (PDB tooling unavailable
  here). Affects panic trace symbol names only.
- Respawn covers failed autostart *domains*; kernel-proven facilities
  are adopted by rc, not yet spawned by init (spec follow-on).
- Boot-time single-user selection implemented in Gate 55
  (`etc/ginux-runlevel` in the measured root).

## Decisions and limitations

- Branch/PR delivery strategy: to be confirmed at gate alignment.
- PID 1 is a host-namespace identity; container inits keep their own
      container-local PID 1 projection (unchanged).
- "Reaping" on Ginux means consuming lifecycle events and releasing
  domain/service state, since host facilities are capability domains,
  not forked children; the ABI spec must state this explicitly.

## Review policy and outcome

Checkpoint gate: architectural pivot (ADR 0005). Stop for human review at
gate alignment and again on completion; do not auto-close.
