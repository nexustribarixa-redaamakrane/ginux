# Gate 97: AArch64 Linux ABI nanosleep and clock_nanosleep

## Goal

Add real sleeping to the AArch64 Linux compatibility ABI and prove that the
elapsed time is observable through `clock_gettime(CLOCK_MONOTONIC)`.

## Completed work

- [x] `nanosleep` (101) converts a relative `struct timespec` to architected
      counter ticks and waits until the counter reaches the deadline.
- [x] `clock_nanosleep` (115) supports relative and `TIMER_ABSTIME` absolute
      deadlines on `CLOCK_MONOTONIC`/`CLOCK_REALTIME`; other clocks are
      rejected with `EINVAL`.
- [x] Malformed timespecs (`tv_nsec >= 1e9`) return `EINVAL`; a zero remainder
      is written when requested.
- [x] The ABI probe sleeps 5 ms (nanosleep), 1 ms (relative clock_nanosleep),
      verifies the monotonic clock advanced by at least 4 ms / 0.8 ms,
      completes a past absolute deadline, and checks `EINVAL` on a malformed
      timespec.

## Evidence

- QEMU serial: `a64-abi: sleep OK` after the existing `a64-abi: clock OK`.
- Full AArch64 smoke (GICv2/GICv3) asserting the new marker.

## Remaining

- Sleeps are implemented as counter-spin waits; they do not block the vCPU or
  yield to other EL0 threads.
- Signal interruption and `EINTR` semantics are not implemented yet.
