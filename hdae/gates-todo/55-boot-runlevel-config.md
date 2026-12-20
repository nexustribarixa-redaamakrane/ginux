# Boot runlevel from measured root

## Source

Delegated continuation (human directive 2026-12-08/09) after Gate 54.
Closes the Gate 47 limitation "boot-time single-user selection".

## Goal

Init reads `etc/ginux-runlevel` from the measured root at boot:
`single` → enter single-user (domains stopped, login prompt) before
the shell loop; anything else (or missing file) → multiuser as today.

## Design

- Controller at startup (after rc adoption print, before shell loop):
  spawn base-cat? No — a spawn at this point works (managed loop is
  running once controller is resident). But simpler and robust:
  read the file directly with the controller's own root fd via
  ROOT_READ (the pre-Gate-50 builtin mechanism, still available:
  controller holds ROOT READ grant). One small helper
  `read_root_small(root, path) -> Option<[u8; N]>` + length.
- Trim trailing LF/CR/spaces; exact match `single` → single-user.
- The measured root is built by manifest-tool; add
  `etc/ginux-runlevel` = `multi\n` as the default entry (inode 35),
  kernel pin count 32 -> 33. A deployment image can ship `single\n`
  instead; changing it requires an image rebuild (measured root is
  immutable by design).
- Boot sequence with `single`: print rc lines, then
  `ginux: init: single-user (recovery console)`, spawn login, wait
  for the answer, then enter the shell loop in single-user state
  (subsequent `init multiuser` works as today).

## Non-goals

- Runtime-editable runlevel config (measured root is immutable);
  BootInfo/boot-flags plumbing (possible follow-on).

## Acceptance criteria

- Default image: probe unchanged (multiuser boot).
- `single` image (built by temporarily flipping the manifest entry
  in a test build): boot lands in login prompt before any shell
  prompt; answering `ginux` reaches the shell in single-user.
- check/clippy clean.

## Evidence

- Controller retains ROOT READ grant (boot root 4, fd 4) from boot;
  base-cat proves the read path.
- Implemented: `etc/ginux-runlevel` measured-root entry (inode 35,
  default `multi`), kernel pins 32 -> 33 accepting `multi`/`single`,
  controller `read_boot_runlevel_single` at startup (direct
  ROOT_READ via restored fd-4 constant), enters single-user (with
  login spawn) before the shell loop.
- Default image probe PASS (multiuser boot unchanged, full
  Gate 47–54 regressions).
- `single` test image (entry flipped, rebuilt, probed, restored):
  boot announces single-user and the login prompt appears before
  any shell prompt; answering accepted; shell then reports
  single-user; `init multiuser` works; clean shutdown.
- Clippy clean: controller, kernel, manifest-tool.

## Decisions and limitations

- Delegated gate: no review stop. Boot.sh Linux re-run pending.
- Default shipped content is `multi`; the `single` path is verified
  via a one-off test image build, not the shipped default.
