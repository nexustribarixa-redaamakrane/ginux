//! Minimal PCIe ECAM access and virtio-pci modern-capability discovery for
//! QEMU virt. The ECAM base comes from ACPI MCFG; BARs are firmware-assigned
//! and read back from config space.

use core::sync::atomic::{AtomicU64, Ordering};

const ECAM_BUS_LIMIT: u8 = 8;
const VIRTIO_VENDOR: u16 = 0x1af4;

static ECAM_BASE: AtomicU64 = AtomicU64::new(0);

fn acpi_read_u32(address: u64) -> u32 {
    unsafe { core::ptr::read_unaligned(address as *const u32) }
}

fn acpi_read_u64(address: u64) -> u64 {
    unsafe { core::ptr::read_unaligned(address as *const u64) }
}

fn acpi_find_mcfg(root: u64, entry_size: usize) -> Option<u64> {
    if root == 0 {
        return None;
    }
    let length = acpi_read_u32(root + 4) as usize;
    let mut offset = 36usize;
    while offset + entry_size <= length {
        let entry = if entry_size == 8 {
            acpi_read_u64(root + offset as u64)
        } else {
            acpi_read_u32(root + offset as u64) as u64
        };
        if entry != 0 && acpi_read_u32(entry) == u32::from_le_bytes(*b"MCFG") {
            // MCFG header (36 bytes) + reserved u64, then the first
            // allocation entry's 64-bit base address at offset 44.
            return Some(acpi_read_u64(entry + 44));
        }
        offset += entry_size;
    }
    None
}

/// Locates the PCIe ECAM base from the ACPI MCFG table.
pub(crate) fn init(boot_info: &crate::BootInfo) -> bool {
    let rsdp = boot_info.acpi_rsdp as u64;
    if rsdp == 0 {
        return false;
    }
    let revision = unsafe { core::ptr::read_unaligned((rsdp + 15) as *const u8) };
    let base = if revision >= 2 {
        acpi_find_mcfg(acpi_read_u64(rsdp + 24), 8)
    } else {
        acpi_find_mcfg(acpi_read_u32(rsdp + 16) as u64, 4)
    };
    match base {
        Some(base) if base != 0 => {
            // The ECAM often lives above 4 GiB, outside the RAM identity map.
            if !crate::arch::current::paging::map_identity_device_range(base, 0x1000_0000) {
                return false;
            }
            ECAM_BASE.store(base, Ordering::Release);
            true
        }
        _ => false,
    }
}

fn ecam_base() -> usize {
    ECAM_BASE.load(Ordering::Acquire) as usize
}

pub(crate) const VIRTIO_PCI_COMMON: u8 = 1;
pub(crate) const VIRTIO_PCI_NOTIFY: u8 = 2;
pub(crate) const VIRTIO_PCI_ISR: u8 = 3;
pub(crate) const VIRTIO_PCI_DEVICE: u8 = 4;

fn config_address(bus: u8, device: u8, function: u8, offset: u16) -> usize {
    ecam_base()
        + ((bus as usize) << 20)
        + ((device as usize) << 15)
        + ((function as usize) << 12)
        + offset as usize
}

fn read8(bus: u8, device: u8, function: u8, offset: u16) -> u8 {
    unsafe { core::ptr::read_volatile(config_address(bus, device, function, offset) as *const u8) }
}

fn read16(bus: u8, device: u8, function: u8, offset: u16) -> u16 {
    unsafe { core::ptr::read_volatile(config_address(bus, device, function, offset) as *const u16) }
}

fn read32(bus: u8, device: u8, function: u8, offset: u16) -> u32 {
    unsafe { core::ptr::read_volatile(config_address(bus, device, function, offset) as *const u32) }
}

fn write16(bus: u8, device: u8, function: u8, offset: u16, value: u16) {
    unsafe {
        core::ptr::write_volatile(
            config_address(bus, device, function, offset) as *mut u16,
            value,
        )
    }
}

fn read32_unaligned(bus: u8, device: u8, function: u8, offset: u16) -> u32 {
    let mut value = 0u32;
    for index in 0..4u16 {
        value |= (read8(bus, device, function, offset + index) as u32) << (index * 8);
    }
    value
}

#[allow(dead_code)] // lengths and the PCI address are kept for MSI-X/device work
#[derive(Clone, Copy)]
pub(crate) struct VirtioPci {
    pub(crate) common_bar: u64,
    pub(crate) common_offset: u32,
    pub(crate) common_length: u32,
    pub(crate) notify_bar: u64,
    pub(crate) notify_offset: u32,
    pub(crate) notify_length: u32,
    pub(crate) notify_multiplier: u32,
    pub(crate) isr_bar: u64,
    pub(crate) isr_offset: u32,
    pub(crate) device_bar: u64,
    pub(crate) device_offset: u32,
    pub(crate) bus: u8,
    pub(crate) device: u8,
    pub(crate) function: u8,
    pub(crate) pci_device_id: u16,
    msix_capability: u8,
    msix_entries: u16,
    msix_table_address: u64,
}

impl VirtioPci {
    pub(crate) fn common_address(&self) -> usize {
        (self.common_bar + self.common_offset as u64) as usize
    }
    pub(crate) fn notify_address(&self, notify_offset: u16) -> usize {
        (self.notify_bar
            + self.notify_offset as u64
            + notify_offset as u64 * self.notify_multiplier as u64) as usize
    }
    pub(crate) fn isr_address(&self) -> usize {
        (self.isr_bar + self.isr_offset as u64) as usize
    }

    pub(crate) fn msix_table(&self) -> Option<(u64, u16)> {
        if self.msix_capability == 0 || self.msix_entries == 0 {
            return None;
        }
        Some((self.msix_table_address, self.msix_entries))
    }

    /// Programs one MSI-X table entry (masked while updating).
    pub(crate) fn program_msix_entry(&self, index: u16, address: u64, data: u32) -> bool {
        if index >= self.msix_entries {
            return false;
        }
        let entry = self.msix_table_address + index as u64 * 16;
        unsafe {
            core::ptr::write_volatile(entry as *mut u32, 1); // mask
            core::ptr::write_volatile((entry + 4) as *mut u32, (address >> 32) as u32);
            core::ptr::write_volatile((entry + 8) as *mut u32, data);
            core::ptr::write_volatile(entry as *mut u32, address as u32);
            core::hint::spin_loop();
            core::ptr::write_volatile((entry + 12) as *mut u32, 0); // unmask
        }
        true
    }

    pub(crate) fn set_msix_enabled(&self, enabled: bool) -> bool {
        if self.msix_capability == 0 {
            return false;
        }
        let capability = self.msix_capability as u16;
        let mut control = read16(self.bus, self.device, self.function, capability + 2);
        if enabled {
            control |= 0x8000; // enable
            control &= !0x4000; // clear function mask
        } else {
            control &= !0x8000;
        }
        write16(
            self.bus,
            self.device,
            self.function,
            capability + 2,
            control,
        );
        read16(self.bus, self.device, self.function, capability + 2) & 0x8000
            == if enabled { 0x8000 } else { 0 }
    }
}

/// Finds a virtio block function (modern 0x1042 or transitional 0x1001).
pub(crate) fn find_virtio_block() -> Option<VirtioPci> {
    find_virtio(&[0x1042, 0x1001])
}

/// One discovered virtio PCI function.
#[derive(Clone, Copy)]
pub(crate) struct VirtioFunction {
    pub(crate) pci: VirtioPci,
    pub(crate) device_id: u16,
    pub(crate) device: u8,
    pub(crate) function: u8,
}

/// Enumerates every virtio PCI function (all buses, devices and functions)
/// into `output`, returning how many were found.
pub(crate) fn enumerate_virtio_functions(output: &mut [Option<VirtioFunction>]) -> usize {
    let mut count = 0usize;
    for bus in 0..ECAM_BUS_LIMIT {
        for device in 0..32u8 {
            for function in 0..8u8 {
                let vendor = read16(bus, device, function, 0x00);
                if vendor != VIRTIO_VENDOR {
                    continue;
                }
                let device_id = read16(bus, device, function, 0x02);
                if !matches!(device_id, 0x1000..=0x107f) {
                    continue;
                }
                if let Some(pci) = probe(bus, device, function, device_id) {
                    if count < output.len() {
                        output[count] = Some(VirtioFunction {
                            pci,
                            device_id,
                            device,
                            function,
                        });
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

/// Virtio device-class id (1 network, 2 block, 4 entropy, ...) for a
/// modern/transitional PCI device id.
pub(crate) fn virtio_class(device_id: u16) -> u16 {
    match device_id {
        0x1000 | 0x1041 => 1, // network
        0x1001 | 0x1042 => 2, // block
        0x1002 | 0x1043 => 3, // balloon
        0x1004 | 0x1045 => 4, // entropy
        0x1005 | 0x1044 => 5, // console
        _ => 0,
    }
}

fn find_virtio(device_ids: &[u16]) -> Option<VirtioPci> {
    for bus in 0..ECAM_BUS_LIMIT {
        for device in 0..32u8 {
            let vendor = read16(bus, device, 0, 0x00);
            if vendor != VIRTIO_VENDOR {
                continue;
            }
            let device_id = read16(bus, device, 0, 0x02);
            if !device_ids.contains(&device_id) {
                continue;
            }
            if let Some(pci) = probe(bus, device, 0, device_id) {
                return Some(pci);
            }
            crate::serial_write("ginux: aarch64 virtio-pci probe failed\r\n");
        }
    }
    None
}

fn probe(bus: u8, device: u8, function: u8, device_id: u16) -> Option<VirtioPci> {
    // Memory space + bus master.
    let command = read16(bus, device, function, 0x04);
    write16(bus, device, function, 0x04, command | 0x6);

    let mut bars = [0u64; 6];
    let mut index = 0usize;
    while index < 6 {
        let value = read32(bus, device, function, (0x10 + index * 4) as u16);
        if value & 1 == 1 {
            // I/O BAR: not needed by the modern virtio-pci interface.
            bars[index] = (value & !0x3) as u64;
            index += 1;
        } else if (value >> 1) & 3 == 2 {
            let high = if index + 1 < 6 {
                read32(bus, device, function, (0x10 + (index + 1) * 4) as u16)
            } else {
                0
            };
            bars[index] = ((high as u64) << 32) | (value as u64 & !0xf);
            bars[index + 1] = 0;
            index += 2;
        } else {
            bars[index] = (value as u64) & !0xf;
            index += 1;
        }
    }

    let status = read16(bus, device, function, 0x06);
    if status & 0x10 == 0 {
        return None;
    }
    let mut capability = read8(bus, device, function, 0x34) & !3;
    let mut common = None;
    let mut notify = None;
    let mut isr = None;
    let mut device_cfg = None;
    let mut msix = None;
    for _ in 0..64 {
        if capability == 0 {
            break;
        }
        let id = read8(bus, device, function, capability as u16);
        if id == 0x09 {
            let cfg_type = read8(bus, device, function, capability as u16 + 3);
            let bar = read8(bus, device, function, capability as u16 + 4) as usize;
            // struct virtio_pci_cap: bar is followed by 3 padding bytes,
            // then le32 offset and le32 length.
            let offset = read32_unaligned(bus, device, function, capability as u16 + 8);
            let length = read32_unaligned(bus, device, function, capability as u16 + 12);
            let multiplier = read32_unaligned(bus, device, function, capability as u16 + 16);
            match cfg_type {
                VIRTIO_PCI_COMMON => common = Some((bar, offset, length)),
                VIRTIO_PCI_NOTIFY => notify = Some((bar, offset, length, multiplier)),
                VIRTIO_PCI_ISR => isr = Some((bar, offset)),
                VIRTIO_PCI_DEVICE => device_cfg = Some((bar, offset)),
                _ => {}
            }
        } else if id == 0x11 {
            // Keep MSI-X disabled until the kernel explicitly programs a
            // vector; normal I/O polls the used ring.
            let control = read16(bus, device, function, capability as u16 + 2);
            write16(
                bus,
                device,
                function,
                capability as u16 + 2,
                control & !0x8000,
            );
            msix = Some((capability, control));
        }
        let next = read8(bus, device, function, capability as u16 + 1) & !3;
        if next == 0 || next == capability {
            break;
        }
        capability = next;
    }

    let (common_bar, common_offset, common_length) = common?;
    let (notify_bar, notify_offset, notify_length, notify_multiplier) = notify?;
    let (isr_bar, isr_offset) = isr?;
    let (device_bar, device_offset) = device_cfg.unwrap_or((0, 0));
    for bar in [common_bar, notify_bar, isr_bar, device_bar] {
        if let Some(address) = bars.get(bar) {
            if *address != 0
                && !crate::arch::current::paging::map_identity_device_range(*address, 0x1000)
            {
                crate::serial_write("ginux: aarch64 virtio-pci bar map FAIL\r\n");
                return None;
            }
        }
    }
    let (msix_capability, msix_control) = msix?;
    let msix_table = read32(bus, device, function, msix_capability as u16 + 4);
    let msix_table_bar = (msix_table & 0x7) as usize;
    let msix_table_address = bars
        .get(msix_table_bar)?
        .checked_add((msix_table & !0x7) as u64)?;
    Some(VirtioPci {
        common_bar: *bars.get(common_bar)?,
        common_offset,
        common_length,
        notify_bar: *bars.get(notify_bar)?,
        notify_offset,
        notify_length,
        notify_multiplier,
        isr_bar: *bars.get(isr_bar)?,
        isr_offset,
        device_bar: *bars.get(device_bar)?,
        device_offset,
        bus,
        device,
        function,
        pci_device_id: device_id,
        msix_capability,
        msix_entries: (msix_control & 0x7ff) + 1,
        msix_table_address,
    })
}
