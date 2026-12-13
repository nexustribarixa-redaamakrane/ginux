# Gate 89: AArch64 console line input

## Goal

Implement the native console read-line operation (31) so interactive tools
(`base-login`, `base-shell`) work on AArch64.

## Completed work

- [x] `NATIVE_CONSOLE_READ_LINE_OPERATION` served from the PL011:
      capability check, caller buffer bounds, echo, backspace handling and
      CR/LF termination; returns the line length.

## Evidence

- Interactive login probe: at init's `ginux> ` prompt it typed `login`
  (spawning `native/base-login` from the measured root), waited for
  `login: `, typed `ginux`, and the tool printed `login: accepted` after
  reading the line and comparing it with the measured-root `etc/hostname`.
- The same run shows init's rc sequence: `ginux: init PID 1: rc sequence`,
  `rc: multiuser reached`.
