# Gate 94: AArch64 multi-segment TCP exchange

## Goal

Move the AArch64 TCP client beyond one frame: send a 3 KB payload in
MSS-sized segments and reassemble the echoed stream in sequence order.

## Completed work

- [x] 3 KB deterministic payload sent as 1400-byte segments with correct
      per-segment sequence numbers.
- [x] Echoed stream reassembled by expected sequence, payload verified
      byte-for-byte, each segment acknowledged.
- [x] TX path enlarged to 2048-byte frames (the virtio TX buffer and the
      smoke's frame buffer) so a full MSS segment fits.
- [x] The host echo server now echoes continuously until the client closes.

## Evidence

- QEMU serial: `virtio-net TCP OK` with all 3000 bytes echoed
  (`tcp dbg total echoed=3000` during bring-up, removed after).
- Full AArch64 smoke (GICv2/GICv3).

## Remaining

- No retransmission timer or congestion control; out-of-order segments are
  skipped rather than buffered.
