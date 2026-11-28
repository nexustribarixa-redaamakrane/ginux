# Gate 2: Reproducible toolchain and truthful baseline

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

## Goal

A POSIX build environment with the required Clang target can run the repository's
static and QEMU gates, and a fresh baseline record resolves the contradiction
between the recorded `make test` failure and the legacy ledger's claimed pass.

## Approved scope

- Verify and, if needed, complete a WSL2/Linux build environment with LLVM/Clang
  supporting `x86_64-none-elf`, plus OVMF and QEMU.
- Fix host-specific harness issues only where they block baseline execution;
  record any workaround as evidence rather than hiding it.
- Run `make doctor`, `make check`, `make test`, `make test-rocky-systemd`, and
  the Linux ABI report; archive exact commands, exit statuses, and key output.
- Determine which claim about `make test` is true at this commit and record the
  failing criterion precisely if the failure reproduces.
- Update `hdae/plasma/STATUS.md` with the verified baseline.

## Non-goals

- Kernel code or ABI changes (Gates 3 onward).
- Installing or building Qt, Mesa, D-Bus, or KDE components.
- Commits, pushes, or gate closure without checkpoint acceptance.
- Modifying the legacy root `hdae/` records.

## Completed work

- [x] WSL Ubuntu 2 environment verified; Linux toolchain installed with explicit
      human authorization: `clang` 18.1.3, `make`, `build-essential`,
      `qemu-system-x86` 8.2.2, OVMF, `ripgrep`, `curl`, `ca-certificates`, and
      rustup with Rust 1.99.0.
- [x] Bare-metal C syntax check passed with `clang -target x86_64-none-elf`.
- [x] `make doctor` passes (cargo, rustc, clang, QEMU, Q35 IOMMU, virtio-blk/net
      platform DMA, OVMF code and variables).
- [x] `make check` passes, including architecture checks, Linux compatibility
      ledger (53/257/48/17/0), ABI C conformance, host unit tests, clippy, and
      cargo tests.
- [x] `make test` executed and archived twice, with artifacts preserved.
- [x] `make test-rocky-systemd` executed and archived; console login target
      passed with a longer runtime timeout and an ext4-backed volume.
- [x] README-vs-legacy-ledger `make test` conflict resolved by fresh evidence.
- [x] Baseline evidence stored under `hdae/plasma/evidence/`.

## Remaining work

- [x] Human checkpoint acceptance of this gate (2026-11-28).
- [x] Commit and push authorization granted by the human (2026-11-28).
- [ ] Investigate the corrupt-media `make test` failure in a later gate; it is
      recorded here as a known baseline limitation, not hidden or waived.

## Acceptance criteria

- `clang --version` works in the POSIX build environment and
  `clang -target x86_64-none-elf -std=c11 -fsyntax-only` compiles
  `tests/abi/native-service-v0.c`.
- `make doctor` completes with exit status 0.
- `make check` completes with exit status 0.
- `make test` result is recorded with exact failing or passing markers; the
  README-vs-legacy-ledger conflict is resolved by evidence, not assumption.
- `make test-rocky-systemd` result is recorded.
- Baseline artifacts are stored in a track-owned evidence path and cited in
  `STATUS.md`.
- No kernel source file is modified.

## Verification plan

- `wsl --status` -> WSL available with a usable Linux distribution.
- `wsl -e bash -lc 'clang --version; clang -target x86_64-none-elf -std=c11 -ffreestanding -fsyntax-only -I. tests/abi/native-service-v0.c'`
  -> Clang version printed; syntax-only compile exits 0.
- `make doctor` -> exit status 0.
- `make check` -> exit status 0.
- `make test` -> exit status and serial markers archived verbatim.
- `make test-rocky-systemd` -> exit status and login marker archived verbatim.
- `git diff --name-only` -> no kernel source changes.

## Evidence

- `wsl --status` / `wsl -l -v` -> Ubuntu running, WSL version 2.
- Inside WSL: `clang --version` -> Ubuntu clang 18.1.3;
  `clang -target x86_64-none-elf -std=c11 -ffreestanding -fsyntax-only -I. tests/abi/native-service-v0.c`
  -> exit 0; `rustc --version`/`cargo --version` -> 1.99.0;
  `qemu-system-x86_64 --version` -> 8.2.2.
- `make doctor` -> exit 0; all nine prerequisite lines `ok`, host
  `Linux/x86_64 via tcg`, OVMF code/vars at
  `/usr/share/OVMF/OVMF_CODE_4M.fd` and `OVMF_VARS_4M.fd`.
- `make check` -> exit 0. Notable lines: `Architecture consistency check
  passed`, `Linux compatibility matrix check passed (53 complete, 257 partial,
  48 policy-denied, 17 unsupported, 0 missing)`, `Native service ABI C
  conformance passed`, and all cargo test suites passed.
- `make test` -> exit 2. Initial boot reached `GINUX_KERNEL_OK`, all nine Linux
  ELF/runtime categories PASS, and explicitly printed
  `ginux: persistent Linux PID 1 supervisor lifecycle validated`. The final
  failure is `Boot test failed: corrupt nonempty volume media was not rejected
  safely.` at `tests/qemu/boot.sh:686`. Log:
  `hdae/plasma/evidence/gate2-make-test-artifacts.log`; artifacts:
  `build/plasma-evidence/boot/`.
- `make test-rocky-systemd` first attempt -> exit 2 because `truncate` of a
  64 GiB volume on `/mnt/c` failed with `No space left on device` (only 15 GiB
  free). Second attempt with an ext4 volume and the default 420 s runtime
  timeout -> timed out after a 214 s OCI transfer. Third attempt with
  `GINUX_VOLUME_IMAGE=/home/karimabenda/ginux-rocky-volume.raw`,
  `GINUX_ROCKY_VOLUME_SIZE=8G`, `GINUX_ROCKY_RUNTIME_TIMEOUT=900` -> exit 0;
  `Rocky systemd console login target passed.` and `Rocky background start
  returned to the controller with observable boot state.` Log:
  `hdae/plasma/evidence/gate2-rocky-systemd-timeout900.log`.
- Conflict resolution: the README's recorded post-`execve()` supervisor failure
  does **not** reproduce at this commit in this environment; the legacy
  `hdae/STATUS.md` full-pass claim is also false because `make test` fails in
  the corrupt-media subtest. Neither earlier claim is authoritative; this
  evidence is.

## Decisions and limitations

- The human reported LLVM and WSL already installed, but verification showed
  the Windows LLVM install does not provide `clang` inside WSL and no Linux Rust
  toolchain existed. The human then explicitly authorized apt/rustup installs
  inside WSL, which were performed as root for apt and as the normal user for
  rustup.
- The repository's bash scripts and `profiles/minimal-system-v0/profile.tsv`
  had CRLF working-tree endings under `core.autocrlf=true`, causing
  `/usr/bin/env: 'bash\r': Permission denied` and a manifest LF validation
  failure. They were normalized to LF with `sed -i 's/\r$//'`. Git reports
  content-identical files (`git diff` is empty for them); no source content was
  changed.
- `make doctor` does not check `ripgrep`; `make check` failed until
  `apt-get install ripgrep` was added. This is a documented harness gap.
- `boot/efi/src/generated_boot.rs` was regenerated by the build with LF endings
  and was restored to HEAD; it is a generated artifact with no intentional
  change.
- `make test-rocky-systemd` requires a volume on ext4 rather than `/mnt/c` and
  a runtime timeout above the 420 s default on this TCG host. These are
  environment settings, not kernel changes.
- The corrupt-media failure remains unexplained. The preserved log shows the
  corrupt boot emitted only firmware console bytes before being killed after
  the script's fixed 30 s wait. A direct manual reproduction showed the kernel
  initializing a volume from zeroed media rather than panicking in that
  scenario. Root cause is deferred to a later storage/qualification gate; it is
  not silently treated as a pass.
- No ETA was committed; Gate 2 is the point where a bounded estimate for later
  gates becomes possible, but no estimate is asserted here.

## Delivery strategy

- Working branch: `ginux` in `nexustribarixa-redaamakrane/ginux`.
- Intended base: none.
- Pull request: not intended.
- Planned commits: one coherent `build(plasma): establish reproducible baseline`
  commit containing evidence and status updates, only when authorized.
- Actual commits: the Gate 2 baseline commit on branch `ginux` (see git log),
  pushed to `fork/ginux` with upstream tracking set.

## Review policy and outcome

Checkpoint, authorized by the human on 2026-11-27. The human accepted the gate
and authorized commit and push on 2026-11-28. Outcome: passed and accepted; gate
closed under checkpoint review. The unresolved corrupt-media failure is recorded
as a limitation and deferred to a later gate, not treated as a gate pass by
assumption.
