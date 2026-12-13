# Gate 87: AArch64 measured-root directory listing

## Goal

Make `ls` work through init's shell on AArch64 (`READ_DIRECTORY`).

## Completed work

- [x] Prefix-tolerant directory iteration (`published_next_child_prefixed`):
      the CPIO archive stores `etc/hostname` without an explicit `etc` node.
- [x] Directory record header carries the v4 ABI version at offset 4
      (base-ls rejects records whose version is not 4).
- [x] Record fields: size, version, next cursor, mode, name size, name.

## Evidence

- Shell probe typing `ls etc` printed the measured-root entries:
  `hostname`, `os-release`, `motd`, `ginux-runlevel`, `ginux-system-profile`.
- Normal AArch64 smoke (GICv2/GICv3).
