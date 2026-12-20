# Native tool spawn ABI + standalone base-echo

## Source

Delegated continuation (human: "don't stop at checkpoints, make em and
continue from em", 2026-12-08) after Gate 48. ADR 0005 distro direction.

## Goal

Init can launch standalone native tool programs on demand: a new
freestanding native-ABI program (`base-echo`) lives in the measured
root at `native/base-echo`, and the controller's `echo` command runs it
through a new kernel spawn operation instead of a builtin.

## Design

- New domain-control sub-ops `DOMAIN_SPAWN_TOOL` (17) +
  `DOMAIN_SPAWN_TOOL_QUERY` (18) on the existing MANAGE-gated
  controller path. Request (`NativeSpawnToolRequestV0`, 48 bytes):
  measured-root path, argument text (<=128 bytes), reserved word.
- DEFERRED execution (revised after QEMU evidence): a tool cannot run
  nested inside the controller trap — `activate_user_root` requires
  the tool thread to be the scheduler's current thread. So the trap
  stages the request into kernel spawn slots and suspends init
  (container-lifecycle wait, mirroring network DHCP); the kernel
  managed loop runs the tool (ELF from published root, console
  WRITE-only auxiliary domain, small-service address space,
  `NativeToolBootV0` boot record), then stores the outcome for the
  query sub-op (1 = completed, 2 = failed). x86_64 only in v0
  (aarch64 stubs return no request).
- Tool program (`services/base-echo`): freestanding Rust, native
  `int 0x80` ABI like other services, identity-checked, writes its
  argument text + newline to the console capability, exits COMPLETED.
- Controller `echo` now spawns the tool; text is the joined arguments
  (<=128 bytes, else `echo: argument too long`). Spawn failure reports
  `echo: spawn failed` (no builtin fallback, so failures stay visible).

## Scope

- `crates/native-abi`: spawn request/boot-record types + constants.
- `specs/abi/control-v4.rs`: `DOMAIN_SPAWN_TOOL = 17`.
- `services/base-echo`: new freestanding binary + Makefile target,
  embedded by manifest-tool at `native/base-echo` (pinned entry count
  28 -> 29; kernel pinned-image checks updated).
- Kernel: `spawn_native_tool` in `address_space.rs`; dispatch branch in
  `container_control` (x86_64 cpu.rs).
- Spec `specs/host/init-v0.md`: spawn section; utilities note updated
  (`echo` is now a spawned program, others remain builtins).

## Non-goals

- Generic lifecycle/respawn for spawned tools; stdin for tools;
  argv beyond one text argument; aarch64 spawn execution.
- Replacing other builtins (cat/uname/...) with programs (follow-on
  per-tool gates using this ABI).

## Acceptance criteria

- QEMU: `echo hello from tool` prints the text (produced by the
  standalone program), prompt returns, init still responsive
  (`status`/`ps` after), clean shutdown.
- Verification boot suite passes; controller relocation budget stays
  within the empirically-safe cap (raise minimally if needed, re-prove
  verification boot).
- Spawn of a missing path fails closed (kernel FAILED -> controller
  error line), no hang.

## Verification plan

- `cargo check`/`clippy -D warnings`: kernel, controller, native-abi,
  base-echo (x86_64-unknown-none).
- `make build`; QEMU probe (echo via tool + Gate 47/48 regressions);
  `make build-verification` + `tests/qemu/boot.sh`.
- Relocation count of base-echo and controller checked against caps.

## Evidence

- Program model: graphics/volume services (bootstrap record via RBX,
  `int 0x80` ops, `NATIVE_CONSOLE_WRITE_OPERATION=9`, lifecycle exit).
- Boot-proof launch pattern: `run_native_graphics_service`
  (`address_space.rs`): aux domain with console WRITE grant,
  `NativeServiceAddressSpace`, `write_boot_info_value`, queue +
  `execute_native_auxiliary`, lifecycle-event validation.
- QEMU probe (strengthened): `echo hello ginux` output now requires
  the tool-printed `hello ginux\n` (LF only — distinguishes from the
  echoed command line), absence of `echo: spawn failed`, responsive
  `status` afterwards, plus full Gate 47/48 regressions and clean
  shutdown rc=0. PASS.
- Two QEMU-discovered defects fixed during the gate:
  1. Nested execution inside the controller trap fails
     `activate_user_root` (tool must be current thread) — redesigned
     to the deferred managed-loop pattern (above).
  2. Completion validation copied the boot proofs' global
     `registered_auxiliary_address_space_count() == 0`, which can
     never hold while the controller is resident — spawn now
     requires return to its pre-spawn baseline.
- `cargo check` + `clippy -D warnings` clean: kernel, controller,
  native-abi, base-echo, manifest-tool (host target).
- base-echo binary: 2,952 bytes, 2 relocations (caps: 64 KiB root
  entry, small-service inspector limits — ample headroom).
- `tests/qemu/boot.sh` in this Windows environment: repeated runs
  failed at shifting points (180 s TCG timeout under load; linked
  ELF probe invariant; corrupt-media case) with the tree carrying
  large concurrent uncommitted aarch64/scheduler work; a HEAD
  worktree run also failed (harness path issue, no serial output).
  Gate 47/48 passed this suite in the main tree earlier. Treat as
  environment/tree instability, re-run on Linux before closing.

## Decisions and limitations

- Delegated gate: no review stop; record evidence and continue.
- Deferred managed-loop execution replaces the originally planned
  nested execution (see Design/Evidence).
- Setup-failure paths cancel/release the staged auxiliary; a domain
  slot consumed by a failed early validation (bad ELF/path) is not
  reclaimed in v0 (bounded by spawn callers; document before reuse
  at scale).
- `tests/qemu/boot.sh` re-run on Linux still required before closing
  (see Evidence).
