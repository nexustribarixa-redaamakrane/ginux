# Standalone native ps program

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 56.

## Goal

`ps` runs as a standalone native program (`services/base-ps`,
measured root `native/base-ps`) spawned by init, formatting host
inspection records itself. Removes `show_processes` from the
controller.

## Design

- Spawn grant generalization: replace `want_root: bool` with a
  three-way mode derived from the tool path in the managed loop:
  - root tools (base-cat/base-ls/base-login): ROOT READ second grant
    (existing).
  - `native/base-ps`: host READ second grant (control-plane boot
    root 0, object 1) carried in the boot record `root_capability`
    field (renamed semantics: second capability handle; document).
  - others: console WRITE only.
- base-ps: enumerate via HOST_INSPECT (op 32, ENUMERATE+STATUS),
  format `PID    PPID   STATE  NAME` rows in a local buffer (bulk
  writes), kind names: controller→`init`, domain-init→`unknown`
  (name resolution needs domain QUERY — out of scope for the
  program; the builtin had it via domain_for_pid. v0 prints
  `domain-init` for kind 2 plus `:init` suffix as before).
  Wait — losing the domain NAME in ps output is a regression vs
  the builtin (`demo:init`). Options: (a) give base-ps domain
  QUERY too (object 1 MANAGE?) — host_inspect needs READ on 1;
  domain query goes through DOMAIN_CONTROL_OPERATION (object 1
  MANAGE). Granting MANAGE to a tool just to print names widens
  authority; (b) accept `domain-init:init`. Choose (b) for v0 and
  record it; harness expectations updated accordingly.
- Controller: `ps` spawns base-ps; delete `show_processes`
  (keep `proc_request` if `show_init_status`/`list_proc_directory`
  still use it — they do).
- Manifest embeds base-ps (entries 35 -> 36, inode 38); pins updated.

## Non-goals

- Domain-name resolution in ps output (recorded regression, v0).
- `ls /proc` migration (uses the same inspect path; follow-on).

## Acceptance criteria

- QEMU: `ps` shows header + `1 0 R init` row from the program; no
  spawn failure; prior gates pass (harness ps-row expectation
  updated for kind-2 naming).
- check/clippy clean.

## Evidence

- `host_inspect` requires object-1 READ; enumerate/status record
  format already used by the controller builtin.
- Implemented: `ToolSecondGrant {None, RootRead, HostRead}`
  replacing `want_root: bool` (kernel validates the exact grant
  per mode), `services/base-ps`, manifest embeds it (entries
  35 -> 36), controller `ps` spawns it; `show_processes` and
  `domain_for_pid` deleted.
- QEMU probe PASS: program prints the PID table
  (`1   0   R    init`), no spawn failure; Gate 47–56 regressions
  pass. Harness ps-row spacing updated in controller-console.sh
  and linux-abi-report.sh.
- Clippy clean: controller, kernel, base-ps, manifest-tool.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
- ps kind-2 rows lose the domain name in v0 (see Design).
