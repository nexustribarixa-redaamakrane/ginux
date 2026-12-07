use crate::memory::FrameLease;
use super::paging::MmioMapping;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IsolatedInterruptCompletion {
    Completed,
    TimedOut,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct MsixCapability {
    pub(crate) capability_offset: u8,
    pub(crate) vector_count: u16,
    pub(crate) table_bar_address: u64,
    pub(crate) table_offset: u32,
    pub(crate) table_length: u32,
    pub(crate) pba_bar_address: u64,
    pub(crate) pba_offset: u32,
    pub(crate) pba_length: u32,
    pub(crate) function_masked: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioBlockDevice {
    pub(crate) bus: u8,
    pub(crate) device: u8,
    pub(crate) function: u8,
    pub(crate) common_bar_address: u64,
    pub(crate) common_offset: u32,
    pub(crate) common_length: u32,
    pub(crate) notify_multiplier: u32,
    pub(crate) capability_count: u8,
    pub(crate) msix: MsixCapability,
}

impl VirtioBlockDevice {
    pub(crate) fn common_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn device_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn notify_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn msix_table_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn msix_pba_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn msix_mmio_span(self) -> Option<(u64, usize)> { None }
    pub(crate) fn status_register_physical(self) -> Option<u64> { None }
    pub(crate) fn mmio_span(self) -> Option<(u64, usize)> { None }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioNetworkDevice {
    pub(crate) bus: u8,
    pub(crate) device: u8,
    pub(crate) function: u8,
    pub(crate) common_bar_address: u64,
    pub(crate) common_offset: u32,
    pub(crate) common_length: u32,
    pub(crate) notify_multiplier: u32,
    pub(crate) capability_count: u8,
    pub(crate) msix: MsixCapability,
}

impl VirtioNetworkDevice {
    pub(crate) fn common_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn device_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn notify_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn msix_table_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn msix_pba_region(self) -> Option<(u64, usize)> { None }
    pub(crate) fn msix_mmio_span(self) -> Option<(u64, usize)> { None }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioBlockInitialization {
    pub(crate) offered_features: u64,
    pub(crate) accepted_features: u64,
    pub(crate) queue_count: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioNetworkInitialization {
    pub(crate) offered_features: u64,
    pub(crate) accepted_features: u64,
    pub(crate) queue_count: u16,
    pub(crate) mac: [u8; 6],
    pub(crate) receive_queue_size: u16,
    pub(crate) transmit_queue_size: u16,
    pub(crate) receive_notification: u64,
    pub(crate) transmit_notification: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioNetworkTransmit {
    pub(crate) frame_length: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioNetworkReceive {
    pub(crate) frame_length: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioNetworkDmaFault {
    pub(crate) completion_published: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtioBlockRead {
    pub(crate) capacity_sectors: u64,
    pub(crate) used_length: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct UnmappedDmaAttempt {
    completion_published: bool,
    used_index: u16,
    used_id: u32,
    used_length: u32,
    request_status: u8,
    device_status: u8,
    mapped_payload_unchanged: bool,
    descriptor_unchanged: bool,
}

impl UnmappedDmaAttempt {
    pub(crate) fn transport_outcome_is_bounded(&self, _prior_used_index: u16) -> bool { false }
}

pub(crate) struct VirtioBlockBackend {
    _private: (),
}

impl VirtioBlockBackend {
    pub(crate) fn start(
        _device: VirtioBlockDevice,
        _mapping: MmioMapping,
        _dma_physical: u64,
        _dma_virtual: usize,
    ) -> Option<Self> { None }

    pub(crate) fn capacity_sectors(&mut self) -> u64 { 0 }
    pub(crate) fn finish(&mut self) -> bool { false }
    pub(crate) fn read_sectors(&mut self, _sector: usize, _output: &mut [u8]) -> bool { false }
}

impl ginux_volume_service::BlockDevice for VirtioBlockBackend {
    fn read_sector(&mut self, _sector: usize, _output: &mut [u8; ginux_volume_format::SECTOR_SIZE]) -> bool { false }
    fn write_sector(&mut self, _sector: usize, _input: &[u8; ginux_volume_format::SECTOR_SIZE]) -> bool { false }
    fn flush(&mut self) -> bool { false }
}

pub(crate) fn discover_virtio_block() -> Option<VirtioBlockDevice> { None }
pub(crate) fn discover_virtio_network() -> Option<VirtioNetworkDevice> { None }
pub(crate) fn verify_parser_rejections(_device: VirtioBlockDevice) -> bool { false }
pub(crate) fn verify_network_parser_rejections(_device: VirtioNetworkDevice) -> bool { false }
pub(crate) fn network_function_command(_device: VirtioNetworkDevice) -> u16 { 0 }
pub(crate) fn revoke_network_function(_device: VirtioNetworkDevice) -> bool { false }
pub(crate) fn network_function_is_disabled(_device: VirtioNetworkDevice) -> bool { true }
pub(crate) fn network_msix_is_disabled(_device: VirtioNetworkDevice) -> bool { true }
pub(crate) fn network_device_is_reset(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { true }
pub(crate) fn bus_master_is_disabled(_device: VirtioBlockDevice) -> bool { true }
pub(crate) fn device_is_reset(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool { true }
pub(crate) fn verify_network_feature_rejections(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn verify_network_queue_rejections(_init: VirtioNetworkInitialization) -> bool { false }
pub(crate) fn verify_network_msix_programming_rejections(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn program_masked_network_msix_vectors(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn network_msix_vectors_are_masked(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { true }
pub(crate) fn verify_msix_programming_rejections(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn program_masked_msix_vector(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn initialize_without_dma(_device: VirtioBlockDevice, _mapping: MmioMapping) -> Option<VirtioBlockInitialization> { None }
pub(crate) fn initialize_network_without_dma(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> Option<VirtioNetworkInitialization> { None }
pub(crate) fn verify_feature_rejections(_device: VirtioBlockDevice, _mapping: MmioMapping, _init: VirtioBlockInitialization) -> bool { false }
pub(crate) fn verify_queue_rejections() -> bool { false }
pub(crate) fn read_blank_sector_interrupt(_backend: &mut VirtioBlockBackend) -> Option<VirtioBlockRead> { None }
pub(crate) fn verify_network_dma_layout() -> bool { false }
pub(crate) fn verify_network_dma_layout_rejections() -> bool { false }
pub(crate) fn activate_network_queues_without_io(_device: VirtioNetworkDevice, _mapping: MmioMapping, _init: VirtioNetworkInitialization, _dma: FrameLease) -> bool { false }
pub(crate) fn transmit_network_probe(_device: VirtioNetworkDevice, _mapping: MmioMapping, _init: VirtioNetworkInitialization) -> Option<VirtioNetworkTransmit> { None }
pub(crate) fn attempt_unmapped_network_receive(_device: VirtioNetworkDevice, _mapping: MmioMapping, _init: VirtioNetworkInitialization) -> Option<VirtioNetworkDmaFault> { None }
pub(crate) fn receive_network_arp_reply(_device: VirtioNetworkDevice, _mapping: MmioMapping, _init: VirtioNetworkInitialization) -> Option<VirtioNetworkReceive> { None }
pub(crate) fn quiesce(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn read_mmio_u32(_address: usize) -> u32 { 0 }
pub(crate) fn write_mmio_u32(_address: usize, _value: u32) {}

pub(crate) fn quiesce_isolated_network_interrupt(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _msix_mapping: MmioMapping, _domain: u64, _request: u64) -> bool { false }
pub(crate) fn quiesce_isolated_network(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn device_active_queue_is_bound(_device: VirtioBlockDevice, _mapping: MmioMapping, _dma_physical: u64) -> bool { false }
pub(crate) fn quiesce_isolated_interrupt(_device: VirtioBlockDevice, _mapping: MmioMapping, _msix_mapping: MmioMapping, _domain: u64, _request: u64) -> bool { false }
pub(crate) fn set_msix_control_raw(_device: VirtioBlockDevice, _value: u16) {}
pub(crate) fn set_msix_entry_mask_raw(_device: VirtioBlockDevice, _index: u16, _masked: bool) {}
pub(crate) fn set_pci_command(_bus: u8, _device: u8, _function: u8, _value: u16) {}
pub(crate) fn retire_virtio_interrupt_at(_slot: usize) {}
pub(crate) fn network_arp_reply_is_valid(_frame: &[u8]) -> bool { false }
pub(crate) fn activate_kernel_network_queues(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn negotiate_network(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> Option<VirtioNetworkInitialization> { None }
pub(crate) fn network_queues_are_bound(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn read_common_u64(_base: usize, _offset: usize) -> u64 { 0 }
pub(crate) fn network_dma_layout_is_valid(_init: VirtioNetworkInitialization) -> bool { false }
pub(crate) fn activate_isolated_network_interrupt_queues(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _dma_physical: u64, _dma_virtual: usize, _domain: u64, _request: u64) -> bool { false }
pub(crate) fn activate_isolated_network_empty_queues(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn program_masked_msix_vector_raw(_device: VirtioNetworkDevice, _mapping: MmioMapping, _index: u16, _address: u64, _data: u32) -> bool { false }
pub(crate) fn isolated_network_interrupt_wait_ready(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _domain: u64, _request: u64, _dma_physical: u64) -> bool { false }
pub(crate) fn complete_isolated_network_interrupt_wait(_device: VirtioNetworkDevice, _msix_mapping: MmioMapping, _domain: u64, _request: u64, _queue: u16) -> IsolatedInterruptCompletion { IsolatedInterruptCompletion::Failed }
pub(crate) fn corrupt_network_service_arp_reply(_dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn advance_isolated_network_interrupt_wait(_domain: u64, _completed_request: u64, _next_request: u64) -> bool { false }
pub(crate) fn install_virtio_interrupt_at(_slot: usize, _vector: u8) -> bool { false }
pub(crate) fn force_next_network_wait_timeout(_domain: u64, _request: u64) -> bool { false }
pub(crate) fn force_next_network_receive_wait_timeout(_domain: u64, _request: u64) -> bool { false }
pub(crate) fn negotiate(_device: VirtioBlockDevice, _mapping: MmioMapping) -> Option<VirtioBlockInitialization> { None }
pub(crate) fn read_capacity(_device: VirtioBlockDevice, _mapping: MmioMapping) -> u64 { 0 }
pub(crate) fn install_virtio_interrupt(_vector: u8) -> bool { false }
pub(crate) fn prepare_read_request(_device: VirtioBlockDevice, _mapping: MmioMapping, _sector: u64) -> bool { false }
pub(crate) fn read_config_u16(_bus: u8, _device: u8, _function: u8, _offset: u8) -> u16 { 0 }
pub(crate) fn network_msix_vectors_match(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn reset(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool { false }
pub(crate) fn read_config_space(_bus: u8, _device: u8, _function: u8) -> [u32; 64] { [0; 64] }
pub(crate) fn memory_bar(_base: u64) -> bool { false }

pub(crate) fn advance_isolated_interrupt_wait(_domain: u64, _completed_request: u64, _next_request: u64) -> bool { false }
pub(crate) fn arm_isolated_device_interrupt(_device: VirtioBlockDevice, _mapping: MmioMapping, _msix_mapping: MmioMapping, _apic: &super::apic::LocalApic, _domain: u64, _request: u64) -> bool { false }
pub(crate) fn arm_isolated_network_tx_interrupt(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _msix_mapping: MmioMapping, _apic: &super::apic::LocalApic, _domain: u64, _request: u64, _receive: bool) -> bool { false }
pub(crate) fn complete_isolated_interrupt_wait(_device: VirtioBlockDevice, _msix_mapping: MmioMapping, _domain: u64, _request: u64, _notified: bool) -> IsolatedInterruptCompletion { IsolatedInterruptCompletion::Failed }
pub(crate) fn force_next_notified_wait_timeout(_domain: u64, _request: u64) -> bool { false }
pub(crate) fn isolated_interrupt_wait_ready(_device: VirtioBlockDevice, _mapping: MmioMapping, _domain: u64, _request: u64, _dma_physical: u64) -> bool { false }
pub(crate) fn network_empty_queues_are_bound(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _dma_physical: u64, _require_bus_master: bool) -> bool { false }
pub(crate) fn network_interrupt_queues_are_bound(_device: VirtioNetworkDevice, _common_mapping: MmioMapping, _dma_physical: u64, _require_bus_master: bool) -> bool { false }
pub(crate) fn network_service_arp_exchange_is_complete(_dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn network_service_arp_reuse_is_complete(_dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn network_service_dhcp_exchange_is_complete(_dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn network_service_egress_transmit_count_is_complete(_dma_physical: u64, _dma_virtual: usize, _completed: u16) -> bool { false }
pub(crate) fn network_service_icmp_exchange_is_complete(_dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn network_service_transmit_is_complete(_dma_physical: u64, _dma_virtual: usize) -> bool { false }
pub(crate) fn prepare_network_for_isolated_service(_device: VirtioNetworkDevice, _common_mapping: MmioMapping) -> bool { false }
pub(crate) fn queue_zero_notification_register(_device: VirtioBlockDevice, _mapping: MmioMapping) -> Option<u64> { None }

pub(crate) fn probe_virtio_mmio() -> usize {
    const BASE: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    const SLOTS: usize = 32;
    let mut found = 0usize;
    for i in 0..SLOTS {
        let base = BASE + i * STRIDE;
        let magic = unsafe { core::ptr::read_volatile((base + 0x000) as *const u32) };
        if magic != 0x7472_6976 {
            continue;
        }
        let version = unsafe { core::ptr::read_volatile((base + 0x004) as *const u32) };
        let device_id = unsafe { core::ptr::read_volatile((base + 0x008) as *const u32) };
        let vendor_id = unsafe { core::ptr::read_volatile((base + 0x00c) as *const u32) };
        if device_id == 0 {
            continue;
        }
        found += 1;
        crate::serial_write("ginux: aarch64 virtio-mmio slot=");
        crate::serial_write_u64(i as u64);
        crate::serial_write(" version=");
        crate::serial_write_u64(version as u64);
        crate::serial_write(" device=");
        crate::serial_write_u64(device_id as u64);
        crate::serial_write(" vendor=");
        crate::serial_write_u64(vendor_id as u64);
        crate::serial_write("\r\n");
    }
    found
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct VqDesc { addr: u64, len: u32, flags: u16, next: u16 }
#[repr(C, align(2))]
struct VqAvail { flags: u16, idx: u16, ring: [u16; 8], used_event: u16 }
#[repr(C, align(4))]
#[derive(Clone, Copy, Default)]
struct VqUsedElem { id: u32, len: u32 }
#[repr(C, align(4))]
struct VqUsed { flags: u16, idx: u16, ring: [VqUsedElem; 8], avail_event: u16 }

static mut RNG_DESC: [VqDesc; 8] = [VqDesc { addr: 0, len: 0, flags: 0, next: 0 }; 8];
static mut RNG_AVAIL: VqAvail = VqAvail { flags: 0, idx: 0, ring: [0; 8], used_event: 0 };
static mut RNG_USED: VqUsed = VqUsed { flags: 0, idx: 0, ring: [VqUsedElem { id: 0, len: 0 }; 8], avail_event: 0 };
static mut RNG_BUF: [u8; 16] = [0; 16];

fn mmio32(base: usize, off: usize) -> u32 { unsafe { core::ptr::read_volatile((base + off) as *const u32) } }
fn mmio32w(base: usize, off: usize, v: u32) { unsafe { core::ptr::write_volatile((base + off) as *mut u32, v) } }

pub(crate) fn virtio_rng_smoke() -> bool {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    let mut base = 0usize;
    for i in 0..32usize {
        let b = BASE0 + i * STRIDE;
        if mmio32(b, 0x000) == 0x7472_6976 && mmio32(b, 0x008) == 4 {
            base = b;
            break;
        }
    }
    if base == 0 {
        crate::serial_write("ginux: aarch64 virtio-rng not found\r\n");
        return false;
    }
    let version = mmio32(base, 0x004);
    if version != 2 {
        crate::serial_write("ginux: aarch64 virtio-rng unsupported version\r\n");
        return false;
    }
    // Reset
    mmio32w(base, 0x070, 0);
    // Ack + driver
    mmio32w(base, 0x070, 1);
    mmio32w(base, 0x070, 1 | 2);
    // Feature negotiation: accept VIRTIO_F_VERSION_1 (bit 32) if offered.
    mmio32w(base, 0x014, 1); // device features sel = 1
    let f1 = mmio32(base, 0x010);
    mmio32w(base, 0x024, 1); // guest features sel = 1
    mmio32w(base, 0x020, f1 & 1); // accept VERSION_1
    mmio32w(base, 0x014, 0);
    let _f0 = mmio32(base, 0x010);
    mmio32w(base, 0x024, 0);
    mmio32w(base, 0x020, 0);
    // FEATURES_OK then DRIVER_OK
    let mut status = 1u32 | 2 | 8;
    mmio32w(base, 0x070, status);
    let st = mmio32(base, 0x070);
    if (st & 8) == 0 {
        crate::serial_write("ginux: aarch64 virtio-rng features not ok\r\n");
        mmio32w(base, 0x070, 128);
        return false;
    }
    status |= 4; // DRIVER_OK
    mmio32w(base, 0x070, status);

    // Queue 0
    mmio32w(base, 0x030, 0);
    let qmax = mmio32(base, 0x034);
    if qmax == 0 {
        crate::serial_write("ginux: aarch64 virtio-rng no queue\r\n");
        return false;
    }
    let qsize = core::cmp::min(qmax, 8);
    mmio32w(base, 0x038, qsize);
    unsafe {
        RNG_USED.idx = 0;
        RNG_AVAIL.idx = 0;
        RNG_AVAIL.flags = 0;
        for b in RNG_BUF.iter_mut() { *b = 0; }
        let desc = core::ptr::addr_of!(RNG_DESC) as u64;
        let avail = core::ptr::addr_of!(RNG_AVAIL) as u64;
        let used = core::ptr::addr_of!(RNG_USED) as u64;
        mmio32w(base, 0x080, desc as u32);
        mmio32w(base, 0x084, (desc >> 32) as u32);
        mmio32w(base, 0x090, avail as u32);
        mmio32w(base, 0x094, (avail >> 32) as u32);
        mmio32w(base, 0x0a0, used as u32);
        mmio32w(base, 0x0a4, (used >> 32) as u32);
        mmio32w(base, 0x044, 1); // queue ready

        // one descriptor: device-writable buffer
        RNG_DESC[0] = VqDesc { addr: core::ptr::addr_of!(RNG_BUF) as u64, len: RNG_BUF.len() as u32, flags: 2 /* WRITE */, next: 0 };
        RNG_AVAIL.ring[0] = 0;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        RNG_AVAIL.idx = 1;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        mmio32w(base, 0x050, 0); // notify queue 0
    }

    // poll used
    for _ in 0..5_000_000u32 {
        let used_idx = unsafe { core::ptr::read_volatile(&RNG_USED.idx) };
        if used_idx >= 1 {
            let len = unsafe { core::ptr::read_volatile(&RNG_USED.ring[0].len) };
            let mut nonzero = false;
            for i in 0..(len as usize).min(16) {
                if unsafe { core::ptr::read_volatile(&RNG_BUF[i]) } != 0 { nonzero = true; }
            }
            crate::serial_write("ginux: aarch64 virtio-rng bytes=");
            crate::serial_write_u64(len as u64);
            crate::serial_write(nonzero.then_some(" nonzero=1\r\n").unwrap_or(" nonzero=0\r\n"));
            // DRIVER_OK
            mmio32w(base, 0x070, status | 4);
            return len > 0;
        }
        core::hint::spin_loop();
    }
    crate::serial_write("ginux: aarch64 virtio-rng timeout\r\n");
    false
}

static mut BLK_DESC: [VqDesc; 8] = [VqDesc { addr: 0, len: 0, flags: 0, next: 0 }; 8];
static mut BLK_AVAIL: VqAvail = VqAvail { flags: 0, idx: 0, ring: [0; 8], used_event: 0 };
static mut BLK_USED: VqUsed = VqUsed { flags: 0, idx: 0, ring: [VqUsedElem { id: 0, len: 0 }; 8], avail_event: 0 };
#[repr(C)]
struct BlkReq { ty: u32, reserved: u32, sector: u64 }
static mut BLK_REQ: BlkReq = BlkReq { ty: 0, reserved: 0, sector: 0 };
static mut BLK_DATA: [u8; 512] = [0; 512];
static mut BLK_STATUS: [u8; 1] = [0xFF];

/// A virtio-mmio block device with queue 0 configured. Only one instance may
/// be active at a time because the request rings are static bring-up storage.
pub(crate) struct VirtioBlk {
    base: usize,
    queue_size: u16,
}

impl VirtioBlk {
    fn init(base: usize) -> Option<Self> {
        if mmio32(base, 0x004) != 2 {
            return None;
        }
        mmio32w(base, 0x070, 0);
        mmio32w(base, 0x070, 1);
        mmio32w(base, 0x070, 1 | 2);
        mmio32w(base, 0x014, 1);
        let features = mmio32(base, 0x010);
        mmio32w(base, 0x024, 1);
        mmio32w(base, 0x020, features & 1);
        mmio32w(base, 0x014, 0);
        let _features_low = mmio32(base, 0x010);
        mmio32w(base, 0x024, 0);
        mmio32w(base, 0x020, 0);
        let mut status = 1u32 | 2 | 8;
        mmio32w(base, 0x070, status);
        if (mmio32(base, 0x070) & 8) == 0 {
            crate::serial_write("ginux: aarch64 virtio-blk features not ok\r\n");
            mmio32w(base, 0x070, 128);
            return None;
        }
        status |= 4;
        mmio32w(base, 0x070, status);
        mmio32w(base, 0x030, 0);
        let queue_max = mmio32(base, 0x034);
        if queue_max == 0 {
            crate::serial_write("ginux: aarch64 virtio-blk no queue\r\n");
            return None;
        }
        let queue_size = core::cmp::min(queue_max, 8) as u16;
        mmio32w(base, 0x038, queue_size as u32);
        unsafe {
            BLK_USED.idx = 0;
            BLK_AVAIL.idx = 0;
            BLK_AVAIL.flags = 0;
            BLK_STATUS[0] = 0xFF;
            let desc = core::ptr::addr_of!(BLK_DESC) as u64;
            let avail = core::ptr::addr_of!(BLK_AVAIL) as u64;
            let used = core::ptr::addr_of!(BLK_USED) as u64;
            mmio32w(base, 0x080, desc as u32);
            mmio32w(base, 0x084, (desc >> 32) as u32);
            mmio32w(base, 0x090, avail as u32);
            mmio32w(base, 0x094, (avail >> 32) as u32);
            mmio32w(base, 0x0a0, used as u32);
            mmio32w(base, 0x0a4, (used >> 32) as u32);
            mmio32w(base, 0x044, 1);
        }
        Some(Self { base, queue_size })
    }

    /// Reads one 512-byte sector and returns true when the device reported
    /// success.
    fn read_block(&mut self, sector: u64, output: &mut [u8; 512]) -> bool {
        unsafe {
            BLK_REQ = BlkReq { ty: 0, reserved: 0, sector };
            BLK_STATUS[0] = 0xFF;
            BLK_DESC[0] = VqDesc {
                addr: core::ptr::addr_of!(BLK_REQ) as u64,
                len: core::mem::size_of::<BlkReq>() as u32,
                flags: 1,
                next: 1,
            };
            BLK_DESC[1] = VqDesc {
                addr: core::ptr::addr_of!(BLK_DATA) as u64,
                len: 512,
                flags: 2 | 1,
                next: 2,
            };
            BLK_DESC[2] = VqDesc {
                addr: core::ptr::addr_of!(BLK_STATUS) as u64,
                len: 1,
                flags: 2,
                next: 0,
            };
            let slot = (BLK_AVAIL.idx % self.queue_size) as usize;
            BLK_AVAIL.ring[slot] = 0;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            let target = BLK_AVAIL.idx.wrapping_add(1);
            BLK_AVAIL.idx = target;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            mmio32w(self.base, 0x050, 0);
            for _ in 0..10_000_000u32 {
                if core::ptr::read_volatile(&BLK_USED.idx) == target {
                    if core::ptr::read_volatile(&BLK_STATUS[0]) != 0 {
                        return false;
                    }
                    output.copy_from_slice(&*core::ptr::addr_of!(BLK_DATA));
                    return true;
                }
                core::hint::spin_loop();
            }
        }
        crate::serial_write("ginux: aarch64 virtio-blk timeout\r\n");
        false
    }
}

impl super::fat::SectorReader for VirtioBlk {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; 512]) -> bool {
        self.read_block(lba, out)
    }
}

fn find_block_device() -> Option<VirtioBlk> {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    for index in 0..32usize {
        let base = BASE0 + index * STRIDE;
        if mmio32(base, 0x000) == 0x7472_6976 && mmio32(base, 0x008) == 2 {
            if let Some(device) = VirtioBlk::init(base) {
                return Some(device);
            }
        }
    }
    None
}

pub(crate) fn virtio_blk_smoke() -> bool {
    let Some(mut device) = find_block_device() else {
        crate::serial_write("ginux: aarch64 virtio-blk not found\r\n");
        return false;
    };
    let mut data = [0u8; 512];
    let ok = device.read_block(0, &mut data);
    crate::serial_write("ginux: aarch64 virtio-blk status=");
    crate::serial_write_u64(if ok { 0 } else { 1 });
    crate::serial_write("\r\n");
    ok
}

/// Reads a short-named file from a FAT volume exposed as a virtio-mmio disk.
pub(crate) fn load_file_from_fat_disk(name: &[u8; 11], output: &mut [u8]) -> Option<usize> {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    for index in 0..32usize {
        let base = BASE0 + index * STRIDE;
        if mmio32(base, 0x000) != 0x7472_6976 || mmio32(base, 0x008) != 2 {
            continue;
        }
        let Some(mut device) = VirtioBlk::init(base) else { continue; };
        let Some(mut volume) = super::fat::FatVolume::mount(&mut device) else { continue; };
        crate::serial_write("ginux: aarch64 FAT type=");
        crate::serial_write_u64(volume.fat_type() as u64);
        crate::serial_write("\r\n");
        let Some((cluster, size)) = volume.find_file(&mut device, name) else {
            continue;
        };
        if size as usize > output.len() {
            return None;
        }
        let read = volume.read_file(&mut device, cluster, size, output)?;
        return Some(read);
    }
    None
}

static mut NET_RX_DESC: [VqDesc; 8] = [VqDesc { addr: 0, len: 0, flags: 0, next: 0 }; 8];
static mut NET_RX_AVAIL: VqAvail = VqAvail { flags: 0, idx: 0, ring: [0; 8], used_event: 0 };
static mut NET_RX_USED: VqUsed = VqUsed { flags: 0, idx: 0, ring: [VqUsedElem { id: 0, len: 0 }; 8], avail_event: 0 };
static mut NET_RX_BUF: [u8; 2048] = [0; 2048];
static mut NET_TX_DESC: [VqDesc; 8] = [VqDesc { addr: 0, len: 0, flags: 0, next: 0 }; 8];
static mut NET_TX_AVAIL: VqAvail = VqAvail { flags: 0, idx: 0, ring: [0; 8], used_event: 0 };
static mut NET_TX_USED: VqUsed = VqUsed { flags: 0, idx: 0, ring: [VqUsedElem { id: 0, len: 0 }; 8], avail_event: 0 };
static mut NET_TX: [u8; 64] = [0; 64];

pub(crate) fn virtio_net_smoke() -> bool {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    let mut base = 0usize;
    for i in 0..32usize {
        let b = BASE0 + i * STRIDE;
        if mmio32(b, 0x000) == 0x7472_6976 && mmio32(b, 0x008) == 1 { base = b; break; }
    }
    if base == 0 { crate::serial_write("ginux: aarch64 virtio-net not found\r\n"); return false; }
    if mmio32(base, 0x004) != 2 { crate::serial_write("ginux: aarch64 virtio-net unsupported version\r\n"); return false; }
    mmio32w(base, 0x070, 0);
    mmio32w(base, 0x070, 1);
    mmio32w(base, 0x070, 1 | 2);
    mmio32w(base, 0x014, 1); let f1 = mmio32(base, 0x010);
    mmio32w(base, 0x024, 1); mmio32w(base, 0x020, f1 & 1);
    mmio32w(base, 0x014, 0); mmio32w(base, 0x024, 0); mmio32w(base, 0x020, 0);
    let mut status = 1u32 | 2 | 8;
    mmio32w(base, 0x070, status);
    if (mmio32(base, 0x070) & 8) == 0 { crate::serial_write("ginux: aarch64 virtio-net features not ok\r\n"); mmio32w(base, 0x070, 128); return false; }
    status |= 4; mmio32w(base, 0x070, status);

    unsafe {
        // RX queue 0
        mmio32w(base, 0x030, 0);
        let qmax = mmio32(base, 0x034);
        if qmax == 0 { crate::serial_write("ginux: aarch64 virtio-net no rx queue\r\n"); return false; }
        let qsize = core::cmp::min(qmax, 8);
        mmio32w(base, 0x038, qsize);
        NET_RX_USED.idx = 0; NET_RX_AVAIL.idx = 0; NET_RX_AVAIL.flags = 0;
        for b in NET_RX_BUF.iter_mut() { *b = 0; }
        let desc = core::ptr::addr_of!(NET_RX_DESC) as u64;
        let avail = core::ptr::addr_of!(NET_RX_AVAIL) as u64;
        let used = core::ptr::addr_of!(NET_RX_USED) as u64;
        mmio32w(base, 0x080, desc as u32); mmio32w(base, 0x084, (desc >> 32) as u32);
        mmio32w(base, 0x090, avail as u32); mmio32w(base, 0x094, (avail >> 32) as u32);
        mmio32w(base, 0x0a0, used as u32);  mmio32w(base, 0x0a4, (used >> 32) as u32);
        mmio32w(base, 0x044, 1);
        NET_RX_DESC[0] = VqDesc { addr: core::ptr::addr_of!(NET_RX_BUF) as u64, len: NET_RX_BUF.len() as u32, flags: 2 /* WRITE */, next: 0 };
        NET_RX_AVAIL.ring[0] = 0;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        NET_RX_AVAIL.idx = 1;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        mmio32w(base, 0x050, 0); // notify rx queue 0

        // TX queue 1
        mmio32w(base, 0x030, 1);
        let qmax = mmio32(base, 0x034);
        if qmax == 0 { crate::serial_write("ginux: aarch64 virtio-net no tx queue\r\n"); return false; }
        let qsize = core::cmp::min(qmax, 8);
        mmio32w(base, 0x038, qsize);
        NET_TX_USED.idx = 0; NET_TX_AVAIL.idx = 0; NET_TX_AVAIL.flags = 0;
        for b in NET_TX.iter_mut() { *b = 0; }
        for i in 10..16 { NET_TX[i] = 0xff; }
        NET_TX[16]=0x02; NET_TX[17]=0x00; NET_TX[18]=0x00; NET_TX[19]=0x00; NET_TX[20]=0x00; NET_TX[21]=0x01;
        NET_TX[22]=0x08; NET_TX[23]=0x06;
        let desc = core::ptr::addr_of!(NET_TX_DESC) as u64;
        let avail = core::ptr::addr_of!(NET_TX_AVAIL) as u64;
        let used = core::ptr::addr_of!(NET_TX_USED) as u64;
        mmio32w(base, 0x080, desc as u32); mmio32w(base, 0x084, (desc >> 32) as u32);
        mmio32w(base, 0x090, avail as u32); mmio32w(base, 0x094, (avail >> 32) as u32);
        mmio32w(base, 0x0a0, used as u32);  mmio32w(base, 0x0a4, (used >> 32) as u32);
        mmio32w(base, 0x044, 1);
        NET_TX_DESC[0] = VqDesc { addr: core::ptr::addr_of!(NET_TX) as u64, len: NET_TX.len() as u32, flags: 0, next: 0 };
        NET_TX_AVAIL.ring[0] = 0;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        NET_TX_AVAIL.idx = 1;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        mmio32w(base, 0x050, 1); // notify tx queue 1
    }

    let mut tx_ok = false;
    let mut rx_used = 0u16;
    for _ in 0..10_000_000u32 {
        let tu = unsafe { core::ptr::read_volatile(&NET_TX_USED.idx) };
        let ru = unsafe { core::ptr::read_volatile(&NET_RX_USED.idx) };
        if tu >= 1 { tx_ok = true; }
        if ru > rx_used { rx_used = ru; }
        if tx_ok { break; }
        core::hint::spin_loop();
    }
    crate::serial_write("ginux: aarch64 virtio-net tx used=");
    crate::serial_write_u64(unsafe { core::ptr::read_volatile(&NET_TX_USED.idx) } as u64);
    crate::serial_write(" rx used=");
    crate::serial_write_u64(unsafe { core::ptr::read_volatile(&NET_RX_USED.idx) } as u64);
    crate::serial_write("\r\n");
    tx_ok
}
