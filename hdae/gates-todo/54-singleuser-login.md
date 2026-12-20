# Single-user drops into login (getty-style)

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 53.

## Goal

`init singleuser` stops running domains, announces single-user, then
spawns the native login program (getty-style): the operator answers
the login prompt at the recovery console, and control returns to the
init shell afterwards.

## Design

- `enter_singleuser`: after stop + announcement, call
  `spawn_tool(console, host, b"native/base-login", b"login", b"")`.
  On spawn failure the existing `<name>: spawn failed` line prints
  and init continues (already in single-user state).
- Harness (`controller-console.sh`): after `init singleuser`, send
  the hostname (`ginux`) as the login answer before `init status` /
  `init multiuser`. The harness's send_command waits for the next
  `ginux> ` prompt, which only returns after login completes, so
  the answer must be queued as its own command.
- Probe: same sequence expected.

## Non-goals

- Boot-time single-user selection; respawning login on failure
  (init surfaces the failure line and keeps control).
- Real authentication (Gate 53 proof semantics unchanged).

## Acceptance criteria

- QEMU: `init singleuser` → login prompt → answer `ginux` →
  `login: accepted` → shell prompt returns → `init status` reports
  single-user → `init multiuser` works; no spawn failure.
- check/clippy clean for the controller.

## Evidence

- Spawn/deferred execution proven in Gates 49/53; login program
  already takes console input via op 31.
- Implemented: `enter_singleuser` spawns base-login after the
  single-user announcement; harness/probe answer the prompt with
  the hostname.
- QEMU probe PASS: `init singleuser` → login prompt → `ginux` →
  `login: accepted` → shell returns → `init status` single-user →
  `init multiuser` works; no spawn failure. Gate 47–53 regressions
  pass.
- Controller clippy clean.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
