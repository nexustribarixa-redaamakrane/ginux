# BSD numeric runlevels for init

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 59.

## Goal

`init <0|1|3|6>` mirrors BSD runlevels: 0 = shutdown (poweroff),
1 = single-user (with login), 3 = multiuser, 6 = reboot. Unknown
numbers print usage. Existing word commands keep working.

## Design

- The command parser treats the token after `init` as a subcommand
  name, so bare `init 1` requires leaves named `0`/`1`/`3`/`6`
  under INIT_COMMANDS (each with its own command id). Unknown
  levels fall through to the parser's unknown-command usage.
  - `init 0` → init_power(SHUTDOWN)
  - `init 6` → init_power(REBOOT)
  - `init 1` → enter_singleuser + state SingleUser
  - `init 3` → enter_multiuser + state Multiuser
- Probe: `init 1` → login → accepted (answer), `init status`
  single-user, `init 3` → multiuser, `init 9` → usage error.
  (0/6 end the machine; verified by code path sharing with the
  word commands, not probed to completion.)

## Non-goals

- Runlevels 2/4/5 semantics; persistent current-runlevel file.

## Acceptance criteria

- QEMU probe passes the level transitions + error line.
- Clippy clean (controller).

## Evidence

- enter_singleuser/enter_multiuser/init_power proven in Gates 47/54.
- QEMU defect found: `init 1` is parsed as subcommand `1`
  (unknown command) — numeric leaves added instead of a
  `runlevel` argument leaf.
- QEMU probe PASS: `init 1` → login → accepted → single-user;
  `init 3` → multiuser; `init 9` → parser unknown-command usage;
  Gate 47–59 regressions pass.
- Clippy clean (controller).

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
