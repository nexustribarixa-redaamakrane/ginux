# cat /proc/<pid>/status via base-proc

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 58.

## Goal

`cat /proc/N/status` prints a formatted status record for host
process N, produced by the spawned base-proc program (new
`status:<pid>` spawn-text mode). Missing pid prints the cat error
line from the program.

## Design

- base-proc text protocol v2:
  - `""` → list `<pid>/` lines (Gate 58 behavior).
  - `<digits>` → `status` if pid exists else error (Gate 58).
  - `status:<digits>` → STATUS record formatted as
    `Name: <kind-name>` / `Pid:` / `PPid:` / `State:` /
    `Threads:` lines (space separators: the kernel console-write
    filter rejects TAB). Kind names mirror base-ps (`init`,
    `domain-init`, `unknown`).
- Controller `cat`: paths `proc/<digits>/status` spawn base-proc
  with `status:<digits>`; other proc paths keep current behavior
  (error via base-cat spawn → `cat: no such file or directory`
  since proc/* is not in the measured root).
- No manifest/kernel changes (existing binary + HostRead grant).

## Non-goals

- Full procfs file set (cmdline, statm, etc.).

## Acceptance criteria

- QEMU: `cat /proc/1/status` prints Name/Pid/PPid/State lines with
  Pid 1; `cat /proc/999/status` prints the error; no spawn
  failures; prior gates pass.
- check/clippy clean.

## Evidence

- base-proc + HostRead grant proven in Gate 58.
- Implemented: `status:<pid>` mode in base-proc (STATUS record,
  bulk write), controller `cat` routes `proc/<pid>/status` to it.
- QEMU defect found: TAB bytes are rejected by the kernel
  console-write filter → tool faulted after the record formatted.
  Switched status separators to spaces.
- QEMU probe PASS: `Name: init / Pid: 1 / PPid: 0 / State: R /
  Threads: 1` from the program; missing pid prints the error; no
  spawn failures; Gate 47–58 regressions pass.
- Clippy clean: controller, base-proc.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
