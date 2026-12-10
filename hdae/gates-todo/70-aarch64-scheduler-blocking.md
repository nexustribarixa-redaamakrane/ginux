# Gate 70: AArch64 scheduler blocking and wake

## Goal

Add the suspend/resume primitive the deferred spawn path needs: a caller can
block on a token, another thread runs, and the blocked thread resumes with its
saved exception frame.

## Completed work

- [x] `A64sState::Blocked` plus per-thread `home_cpu` and `wake_token` in the
  AP-safe run queue.
- [x] `aarch64_block_current(frame, token)` saves the current frame, marks the
  thread blocked (not queued), and switches to the next runnable thread.
- [x] `aarch64_wake_thread(token)` makes the blocked thread runnable again and
  pushes it onto its home CPU queue.
- [x] Kernel SVC operations `1001` (block) and `1002` (wake) dispatch through
  the AArch64 syscall gate.
- [x] Runtime demo: worker A increments and blocks; worker B runs, wakes A and
  exits; A resumes and only succeeds if it observed B's progress. QEMU smoke
  asserts `ginux: aarch64 blocking switch OK` with `a=2 b=1`.

## Evidence

- QEMU `smoke-gicv2.log`: `blocking a=2 b=1`, `blocking switch OK`.
- QEMU GICv3 run (`manual-gicv3.log`): `smp sched OK`,
  `blocking a=2 b=1`, `blocking switch OK`, then the idle loop.
- `cargo check -p ginux-kernel --target x86_64-unknown-none`: pass.

## Remaining for lifecycle suspend/resume

- Wire the primitive to the shared domain lifecycle API (AArch64 equivalent
  of `suspend_container_lifetime` / `resume_container_lifecycle`).
- Resume a suspended caller from the managed loop after a spawn completes.
