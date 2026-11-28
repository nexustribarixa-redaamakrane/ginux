# Ginux Boot Handoff v6

> **Independent fork notice:** Upstream Ginux (gmkurtzer) stopped developing the standalone kernel and is now a userspace kernel running on Linux. This document belongs to an independent continuation of the original standalone kernel, not the actual upstream Ginux project. See [docs/FORK-NOTICE.md](https://github.com/nexustribarixa-redaamakrane/ginux/blob/ginux/docs/FORK-NOTICE.md).

**Status:** Superseded by the internal version-7 structure in source; retained
as the architectural contract for the wall-clock addition.

The unified EFI image reads the firmware wall clock before
`ExitBootServices`. The boot handoff carries validated Unix seconds to the
kernel. Native TLS services receive that value through their own capability
scoped bootstrap and use it only for certificate-validity checks.

Failure to obtain a credible firmware date is fatal during boot. Ginux never
silently disables certificate time validation and never substitutes a build
timestamp.
