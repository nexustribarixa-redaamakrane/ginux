# Gate 68: AArch64 spawn slots and managed-loop integration

## Goal

Port the deferred `NATIVE_DOMAIN_SPAWN_TOOL` path: trap stages a request and
suspends init, the managed kernel loop runs the tool as the current thread,
and init resumes with the outcome readable through
`NATIVE_DOMAIN_SPAWN_TOOL_QUERY`.

## Status: blocked on the AArch64 domain/address-space port

The spawn path is not independently implementable on AArch64 today. It needs
all of the following, none of which exist in the AArch64 tree:

- Per-domain address-space roots and `activate_user_root` (AArch64 stub
  returns `false`; the kernel has one static page-table root).
- A managed controller loop in AArch64 `kernel_main` (the AArch64 entry is a
  bring-up demo that never executes the controller/init payload).
- `execute_native_controller` / `execute_native_auxiliary` /
  `resume_native_controller` (all AArch64 stubs).
- Scheduler lifecycle suspend/resume for a trap-suspended caller.
- A domain-control trap with a MANAGE capability (`container_control` has no
  AArch64 equivalent).

These are the same prerequisites as the x86 process model, which the AArch64
port has not built (Gate 67 inventory table).

## Work completed here

- Gate 67 implements and proves the native EL0 ABI gate that the spawn path
  will use (`svc #0x80`, boot record in x19, capability-checked console,
  discovery/descriptor/exit).
- Deferred spawn slots are implemented on AArch64 (`cpu.rs`):
  `stage_tool_spawn_request` (trap side), `take_tool_spawn_request` (managed
  loop side), `complete_tool_spawn` and `tool_spawn_result` (query side),
  with the same single-pending-request protocol as x86_64.
- `spawn_slots_self_check` exercises the real state machine at boot:
  stage -> take once -> second take empty -> complete(completed) -> query;
  then a failed round trip; then an oversized path rejected with no request
  left pending. QEMU smoke asserts `ginux: aarch64 spawn slots OK`.
- This gate records the dependency chain so the remaining work is explicit.

## Unblock criteria

- AArch64 domain/address-space port: per-domain roots, controller execution,
  scheduler lifecycle, and the domain-control trap.
- Then: implement spawn slots (`take/complete_tool_spawn`), the MANAGE-gated
  dispatch, the nesting loop, and verify with the AArch64 init probe.

## Evidence

- Gate 67 QEMU PASS: native tool runs at EL0 and exits through the kernel.
- `kernel/src/arch/aarch64/cpu.rs`: stubs listed above for spawn/controller
  execution.
