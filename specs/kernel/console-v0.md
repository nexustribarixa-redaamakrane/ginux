# Bootstrap Console Service v0

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/main/docs/FORK-NOTICE.md).

**Status:** Capability-gated output and bounded interactive input verified from ring 3.

Call-gate operation 6 writes one through eight bytes supplied inline in a
register. The bytes must form valid UCS-X UTF-8-8 (Unicode-compatible) text and
must not contain disallowed C0 control characters (except tab, carriage return,
or newline). The caller must present `WRITE` authority for console object 2; a
handle carrying rights over another object is rejected before output. Success
returns the accepted byte count and failure returns `UINT64_MAX - 2`.

The control-plane hardware proof first attempts the operation with its
host-control handle and requires denial. It then emits `USER_OK\n` with the
manifest-derived console handle and requires a result of eight. The isolated
service receives no console handle and starts after this code path. The QEMU
gate requires exactly one complete record and the kernel's post-run marker.

Call-gate operation 9 copies one through 64 bytes from a mapped userspace
range and writes them atomically when they form valid UCS-X UTF-8-8
(Unicode-compatible) text without disallowed C0 control characters. Call-gate
operation 31 blocks while reading one line from the pinned COM1 console,
accepts printable ASCII and backspace, and copies at most 32 bytes into a
writable userspace range. Input requires `READ` authority for console object 2;
output requires `WRITE`. Successful input renews the bounded call epoch so the
resident controller can remain interactive without acquiring new authority.

The C1 resident controller is a measured static PIE embedded in `GINUX.EFI`.
It owns a read/write console capability and separate read-only measured-root
and host-inspection capabilities. It parses `help`, `status`, `components`,
`ls`, `ps`, and `shutdown` in ring 3, and exits cleanly to request firmware
shutdown. `ls` enumerates the retained authenticated root rather than a
synthetic shell namespace, except that `/proc` is overlaid with the dynamic
global host PID view. `ps` enumerates that procfs view and separately reads each
PID status record. The kernel never interprets controller commands.

This is a synchronous bootstrap primitive, not a production console service.
It spins on QEMU COM1 in kernel context and has no multiplexing, input
cancellation, or device-failure recovery. Ginux's native text encoding is UCS-X
UTF-8-8 (an extension of Unicode; Unicode UTF-8 is valid UTF-8-8). The
framebuffer console decodes UTF-8-8 natively. A later console implementation
must preserve the capability, bounded-copy, and UCS-X UTF-8-8 validity checks at
its boundary.
