# Native Host Init and Process ABI v0

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/main/docs/FORK-NOTICE.md).

**Status:** Implemented first slice (Gate 47, ADR 0005). This contract
covers the host base system only; Linux containers keep the Linux ABI
inside their domains.

## Boot sequence

1. UEFI firmware loads the authenticated `GINUX.EFI` image.
2. The kernel initializes, seals the boot authority envelope, and proves
   boot-required facilities (volume, network, protocol, graphics) from the
   embedded measured payloads.
3. The kernel creates exactly one initial host process — `init`, the
   embedded controller payload promoted to PID 1 — and transfers to it in
   ring 3 with the boot-authorized capabilities. Init does not launch the
   kernel; the kernel launches init.
4. Init runs the rc sequence (below), reaches multiuser, and owns host
   lifecycle until shutdown.

## PID 1 contract

- Host PID 1 is reserved for init. The kernel publication path
  (`publish_controller_process`) must assign PID 1, must fail closed if
  PID 1 was consumed by anything else or is already held by another
  domain, and emits the serial marker `ginux: host init PID 1 published`.
- Init's parent PID is 0. Host inspection (`ps`) reports PID 1, PPID 0,
  state, and the name `init`. Container inits have their own
  container-local PID 1 projection and are unaffected.
- Being PID 1 grants no authority beyond the sealed boot envelope; init
  delegates and revokes capabilities like any other holder, and cannot
  synthesize authority it was not booted with.
- If PID 1 exits, the kernel supervisor relaunches it at most three times
  (existing recovery budget). Exhaustion is fatal and explicit:
  `ginux: host init PID 1 exited repeatedly; halting` followed by the
  kernel fatal path. The system never continues silently without PID 1.

## Init states and rc sequence

States: `single-user`, `multiuser`, plus transient boot/shutdown.

Boot (multiuser target), executed by init after kernel facility proofs:

1. `rc: adopting kernel-proven volume, network, protocol, graphics facilities`
2. Count configured domains: `rc: N domain(s) configured`
3. `rc: multiuser reached`

`init singleuser` stops all running domains (reverse of bring-up intent:
workloads first, facilities stay up for the recovery console) and enters
the recovery console: `ginux: init: single-user (recovery console)`.
Facilities and autostart are not (re)started in single-user.

`init multiuser` (re)starts autostart-flagged domains that are not
running or failed, resets respawn budgets, and reports
`ginux: init: multiuser`.

`init shutdown` / `init reboot` run the ordered shutdown sequence:
stop running domains, then invoke the existing host shutdown/reboot
control operation. The plain `shutdown` shell command retains its
previous direct behavior.

Boot-time selection of the single-user target (boot config field) is a
follow-on; v0 selects the target at runtime via the `init` commands.

## Lifecycle, reaping, and respawn

Host facilities are capability domains, not forked children; "reaping"
means consuming lifecycle state through the control ABI and releasing
domain state — there is no zombie process table on the host.

- Init polls background domain lifecycle each main-loop iteration
  (existing `NATIVE_DOMAIN_POLL_BACKGROUND`).
- A failed autostart-flagged domain in multiuser is restarted by init,
  at most 3 attempts per domain per multiuser entry, emitting
  `ginux: init: respawn NAME attempt N`. Exhausted domains stay failed
  and are reported by `domain list`; init never tight-loops.
- Non-autostart domains are never respawned by init.
- Kernel-proven one-shot facilities (volume/network/protocol/graphics)
  are generation-managed by the kernel today; making init their spawner
  is a follow-on once the spawn contract below is implemented for them.

## Native host process ABI (v0 contract)

Host base-system software (init facilities, future shell/utilities)
targets this contract. It does not require the Linux ABI, glibc, or GNU
packages.

- Execution: authenticated ELF payloads (embedded measured root or
  host-volume installed) loaded by the kernel into a capability domain
  with an explicit grant set; no ambient authority by ancestry.
- Identity: host PID namespace; PID 1 reserved for init; every other
  host process gets a unique host PID, PPID 0 for domains/services
  owned by init, or the owning domain's init PID inside containers.
- Lifecycle: create/configure/start/stop/restart/query through the
  versioned native control ABI (domain operations in
  `crates/native-abi`); terminal states are observable by inspection.
- I/O: console and device access through capability handles (fd numbers
  assigned at spawn), never through global device paths.
- Exit: clean completion vs. rejection/fault are distinct lifecycle
  details; init acts on faulted children per respawn policy above.

Staging note: the current init/controller binary internally enters the
kernel through Linux-numbered syscalls plus the Ginux ioctl UAPI. That
is a transitional implementation detail of PID 1, not this contract;
new host facilities must not add Linux-ABI dependencies, and a native
syscall entry for PID 1 is future work.

## Base console utilities

The init console provides the first base utilities, using only the
native control ABI (Gates 48–49):

- `echo [ARGS...]` — a standalone native program (`native/base-echo`
  in the measured root) spawned by init through the spawn ABI below;
  its output is the joined arguments. Text over 128 bytes reports
  `echo: argument too long`; spawn failure reports `echo: spawn failed`.
- `cat PATH`, `version`, `hostname` — standalone programs spawned by
  init (Gate 50+): `version` and `hostname` spawn `native/base-cat`
  with their fixed paths as spawn text; `cat` spawns it with the
  user path. The program holds an optional root READ grant (boot
  record v1 `root_capability`) and streams via control operation 17
  (`ROOT_READ`, `NativeRootReadRequestV4`): 64-byte offset reads,
  LF translated to CRLF, one bulk console write per chunk (the
  auxiliary call budget is 23 — per-byte writes exhaust it). Missing
  files print `cat: no such file or directory` from the program and
  complete. Read-only; no writable host filesystem in v0.
- `uname` — prints the system name (`Ginux native`).
- `clear` — emits the ANSI clear-screen sequence.

All base utilities are spawned programs by Gate 65; the shell
itself is a spawned program delegating to them.

## Native tool spawn ABI

Init launches standalone native programs from the measured root
through domain-control sub-op `NATIVE_DOMAIN_SPAWN_TOOL` (17;
`DOMAIN_SPAWN_TOOL` in control ABI v4), gated by the same MANAGE
capability as other domain control:

1. The caller stages a `NativeSpawnToolRequestV0` (48 bytes):
   measured-root path, argument text (≤128 bytes), reserved exit
   pointer (ignored in v0).
2. The trap handler validates and copies the request into kernel
   spawn slots, then suspends the caller (container-lifecycle wait)
   — the same deferred pattern as network DHCP.
3. The kernel managed loop takes the request and runs the tool: ELF
   inspected from the published root, least-privilege auxiliary
   domain with a console WRITE-only grant, small-service address
   space, `NativeToolBootV0` boot record (console capability + text)
   in the boot-info page, synchronous execution, lifecycle-event
   validation against the pre-spawn registry baseline (the controller
   itself stays registered).
4. The caller resumes with rax = 0 and reads the outcome with
   sub-op `NATIVE_DOMAIN_SPAWN_TOOL_QUERY` (18): 1 = completed,
   2 = failed (also the value for any setup failure).

Completion validation compares the auxiliary-address-space registry
against its pre-spawn baseline (not zero — the controller itself is
registered while init is resident).

Boot record v1 adds an optional second capability handle (u64, 0 =
none) in the `root_capability` field. The kernel derives the second
grant from the tool path (`tool_spawn_grants`): `base-cat`/`base-ls`/
`base-login` get measured-root READ (control-plane boot root 4);
`base-ps`/`base-proc` get host-object READ (boot root 0, object 1)
for the host-inspect ABI; `base-shell` gets host-object MANAGE
(boot root 0, object 1) so it can itself call SPAWN_TOOL/QUERY.
Tools that need neither (base-echo, base-uname, base-clear) get
console WRITE only. Console READ is added only for `base-login`
and `base-shell` (interactive input via op 31).

Nested spawn: a tool that calls SPAWN_TOOL suspends itself; the
managed-loop runner (`spawn_native_tool`) detects the suspension
(no lifecycle event), runs the child recursively (depth cap 4),
records the outcome in the same result slot, resumes the parent
tool with its saved context, and repeats until the parent exits.
The shell uses this to delegate echo/cat/ls/ps/uname/clear/
version/hostname/proc-status to the standalone tools (Gates 64–65).

Tools are freestanding native-ABI programs (RBX boot record, `int
0x80` operations, lifecycle exit). x86_64 only in v0; the aarch64
request path is stubbed. Spawned tools get no stdin beyond the
console-read op, no argv beyond the single text argument, and no
respawn — lifecycle is managed by init policy above this layer.
The shell's host-MANAGE grant is a v0 tradeoff: a dedicated spawn
object would narrow it (follow-on).

## Out of scope for v0

- Boot-config runlevel selection is implemented via
  `etc/ginux-runlevel` (Gate 55); login programs exist (Gates 53–54).
- Native shell scripting; domain-name resolution in `ps` output;
  spawn argv beyond one text argument, respawn (see spawn ABI
  limits above).
- Facilities spawned by init rather than proven by the kernel at boot.
- BSD rc-script or binary compatibility.
