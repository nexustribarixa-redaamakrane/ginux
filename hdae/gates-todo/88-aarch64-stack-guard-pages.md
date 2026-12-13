# Gate 88: AArch64 stack guard pages

## Goal

Turn the unused pages around the kernel stack into real guard pages so stack
overflow/underflow faults instead of silently corrupting memory.

## Completed work

- [x] `paging::install_guard_page(address)` clears the 4KB L3 entry of a
      kernel-image page, cleans the tables and invalidates the TLB.
- [x] Boot installs guards on the page below the kernel stack and the page
      above its top, then proves both fault through the expected-fault
      recovery path before continuing.

## Evidence

- QEMU serial: `ginux: aarch64 stack guard pages OK`.
- Normal AArch64 smoke asserts the marker and passes on GICv2/GICv3.
