#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

# Open a real QEMU window so the boot can be watched in the guest display.
# The monitor is exposed on a Unix socket for optional screenshots with:
#   printf 'screendump /tmp/ginux-boot.ppm\n' | nc -U /tmp/ginux-observe-monitor.sock
monitor_socket="${GINUX_OBSERVE_MONITOR:-/tmp/ginux-observe-monitor.sock}"
rm -f "$monitor_socket"

if [[ -z "${GINUX_QEMU_DISPLAY:-}" ]]; then
    case "$(uname -s)" in
        Darwin) GINUX_QEMU_DISPLAY=cocoa ;;
        *) GINUX_QEMU_DISPLAY=gtk ;;
    esac
fi
export GINUX_QEMU_DISPLAY

# /mnt/c cannot host the default 64 GiB sparse volume; use the Linux side.
export GINUX_VOLUME_IMAGE="${GINUX_VOLUME_IMAGE:-/home/karimabenda/ginux-observe-volume.raw}"
export GINUX_VOLUME_SIZE="${GINUX_VOLUME_SIZE:-8G}"

echo "Opening Ginux in a QEMU $GINUX_QEMU_DISPLAY window."
echo "Type 'shutdown' in this terminal, or close the QEMU window, to stop."
echo "Monitor socket: $monitor_socket"

exec env GINUX_QEMU_MONITOR="unix:$monitor_socket,server=on,wait=off" \
    "$repo_root/tools/qemu/run.sh"
