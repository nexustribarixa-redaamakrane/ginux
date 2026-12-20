# Verification boot suite re-run

## Source

Delegated continuation (human directive 2026-12-08/09). Gates 49–61
carried a "boot.sh Linux re-run pending" caveat after shifting
failures in a tree with concurrent uncommitted work.

## Goal

One clean attempt at `tests/qemu/boot.sh` on the current tree
(verification-boot image). Record the result honestly; if it fails,
classify whether the failure touches Gate 47–61 code.

## Design

- `make build-verification`, then Git Bash `tests/qemu/boot.sh`
  with `GINUX_ESP_DIR` set (the working invocation from Gate 47).
- On failure: identify the failing marker; check whether the
  failing subsystem was modified by Gates 47–61 or by concurrent
  uncommitted work (aarch64/scheduler diffs in the same tree).

## Non-goals

- Fixing pre-existing/concurrent-tree failures outside Gate 47–61
  scope (record and move on).

## Acceptance criteria

- Result recorded with evidence either way. PASS closes the
  boot.sh caveat for Gates 47–61 except the Rocky gate (separate).

## Evidence

- Gate 47/48: boot.sh PASS in main tree.
- Gate 49: three shifting failures (timeout, ELF probe invariant,
  corrupt-media) amid concurrent churn; HEAD worktree comparison
  inconclusive (harness path issue).
- Gate 62 (2026-12-09): two consecutive boot.sh runs fail at the
  same reproducible point: `Linux dependency mapping contract
  mismatch: 0 0 15` / `1 0 3` inside the Linux ELF-probe verifier
  (`kernel/src/arch/x86_64/cpu.rs:9650`), aborting the volume-IOMMU
  lifecycle proof. `linux_elf.rs` is unchanged vs HEAD; Gates
  47–61 touched spawn/init/tools/console-filter only. The same
  files carry large concurrent uncommitted changes
  (scheduler.rs +147, cpu.rs +148, address_space.rs +159 vs HEAD,
  mixed with Gate 47–61 edits). Classification: failure is in the
  concurrent tree state, not in Gate 47–61 code. Bisecting/fixing
  the concurrent WIP is out of scope for this gate chain.
- Normal (non-verification) image boots to the init prompt with
  Gates 47–61 fully working (probe PASS).

## Decisions and limitations

- Delegated gate: no review stop.
- Outcome: FAILED (classified, not Gate 47–61). The boot.sh caveat
  remains open until the concurrent tree changes are committed/
  bisected and the suite passes on Linux. Gates 47–61 evidence
  stands on the QEMU probe + earlier boot.sh passes (Gates 47/48).
