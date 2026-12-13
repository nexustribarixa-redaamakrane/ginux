# Gate 93: AArch64 general PCIe virtio enumeration

## Goal

Replace the first-match PCIe scan with general enumeration of every virtio
PCI function (all buses, devices and functions).

## Completed work

- [x] `pcie::enumerate_virtio_functions` walks bus 0..8, device 0..32 and
      function 0..8, probing each virtio vendor match and collecting
      `VirtioFunction { pci, device_id, device, function }`.
- [x] `virtio_class(device_id)` maps modern/transitional ids to the virtio
      device class (network, block, entropy, ...).
- [x] Boot prints the discovered functions (count, device, function, id,
      class); the first-match `find_virtio_block` remains for the block path.

## Evidence

- QEMU serial: `PCI virtio functions=1`,
  `PCI virtio device=1 function=0 id=4097 class=2` (the ESP block device,
  discovered without hardcoding its slot).
- Full AArch64 smoke (GICv2/GICv3) asserting the enumeration line.

## Remaining

- Only one virtio-pci device exists in the current QEMU configuration, so
  multi-device enumeration is not exercised; the loop covers all slots.
- PCI I/O BARs and function-level capability instances beyond the first are
  not handled.
