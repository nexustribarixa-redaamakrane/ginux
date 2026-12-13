# Gate 92: AArch64 weighted round-robin scheduler priorities

## Goal

Give the AP-safe AArch64 run queue scheduling weights instead of plain
FIFO round robin, and prove the weights at runtime.

## Completed work

- [x] `A64sThread` carries `priority` and a per-turn `budget`.
- [x] The timer path keeps a thread on the CPU for `priority + 1` ticks per
      turn, then requeues it; a restored thread gets a fresh budget.
- [x] Demo: three CPU-bound workers with priorities 2, 1 and 0 run for the
      same wall-clock window (80 timer ticks), then stop and report work
      counters and completion.

## Evidence

- QEMU serial: `priority work=853017/553893/270358`,
  `priority weights OK` - the counters follow the 3:2:1 quantum ratio.
- Full AArch64 smoke (GICv2/GICv3) with
  `ginux: aarch64 priority weights OK` asserted.

## Remaining

- Priorities are static per thread; no nice/setpriority ABI yet, and the
  queue is still a simple ring (no per-priority sub-queues).
