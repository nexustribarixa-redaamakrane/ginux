# Gate 78: AArch64 EL0 preemption probe robustness

## Goal

Remove the timing flake in the two-thread EL0 preemption proof: a thread that
finished a fixed iteration count before the first timer tick could exit
without ever observing the other thread, failing the gate spuriously.

## Completed work

- [x] The probe now loops until it has observed the other thread's counter
  (or a large safety bound), so a pass requires real interleaving.
- [x] The bound (200M iterations) only prevents a non-preempting kernel from
  hanging; it does not weaken the pass condition.
- [x] The kernel's pass condition now requires both threads to exit 0 and at
  least one preemption overall (a thread may legitimately exit before being
  preempted itself once interleaving is proven).
- [x] Rebuilt the checked-in `preempt.elf`.

## Evidence

- Full `aarch64-smoke.sh` run (GICv2/GICv3) with `a64-preempt ... saw_other=1`
  for both threads and `user preempt OK`.

## Remaining

- The kernel run queue's EL0 thread support is still separate from the
  general run queue; the probe uses the dedicated user-preemption path.
