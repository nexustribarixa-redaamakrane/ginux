# Console harness parity for Gates 53–60 surface

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 60.

## Goal

`tests/qemu/controller-console.sh` drives and asserts the full
native surface added since Gate 52: `login` (accept + reject),
`cat /proc/1/status`, `cat /proc/999/status`, `init 1` (with login
answer), `init 3`, `init 9`, plus spawn-failure absence checks.

## Design

- Command sequence additions (after existing Gates 47–52 entries):
  `cat /proc/1/status`, `cat /proc/999/status`, `login`, `ginux`,
  `login`, `bogus`, `init 1`, `ginux`, `init status`, `init 3`,
  `init 9`.
- Expected-output additions: `Name: init`, `Pid: 1`,
  `login: accepted`, `login: rejected`, `init: unknown runlevel`
  n/a (parser usage instead — assert `Error: unknown command`
  already generic), plus counts: `login: accepted` exactly 2
  (singleuser + login cmd), `login: rejected` exactly 1.
- Rejected-output additions: `spawn failed` must never appear
  (the harness already rejects UNVERIFIED/POLICY-DENIED/
  UNSUPPORTED; add spawn failed).

## Non-goals

- Running the full harness locally (Windows/Git-Bash path limits
  from Gate 47 apply; the QEMU probe is the local verifier).

## Acceptance criteria

- Harness edits are syntactically consistent (bash -n via Git Bash
  if available); probe passes (already covers equivalent checks).
- Clippy unaffected (test-only change).

## Evidence

- Probe equivalents pass (Gates 53–60).
- Implemented: harness drives `cat /proc/1/status`,
  `cat /proc/999/status`, `login` accept+reject, `init 1` (+login
  answer), `init 3`, `init 9`; expects `Name: init`, `Pid: 1`,
  `login: rejected`; rejects any `spawn failed`; counts
  `login: accepted` == 3 and `login: rejected` == 1.
- `bash -n` clean (Git Bash); probe PASS.

## Decisions and limitations

- Delegated gate: no review stop. Full harness run on Linux still
  pending (Gate 47 caveat).
