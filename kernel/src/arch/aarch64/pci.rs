use super::paging::MmioMapping;
use crate::memory::FrameLease;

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
    pub(crate) fn common_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn device_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn notify_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn msix_table_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn msix_pba_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn msix_mmio_span(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn status_register_physical(self) -> Option<u64> {
        None
    }
    pub(crate) fn mmio_span(self) -> Option<(u64, usize)> {
        None
    }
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
    pub(crate) fn common_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn device_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn notify_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn msix_table_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn msix_pba_region(self) -> Option<(u64, usize)> {
        None
    }
    pub(crate) fn msix_mmio_span(self) -> Option<(u64, usize)> {
        None
    }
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
    pub(crate) fn transport_outcome_is_bounded(&self, _prior_used_index: u16) -> bool {
        false
    }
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
    ) -> Option<Self> {
        None
    }

    pub(crate) fn capacity_sectors(&mut self) -> u64 {
        0
    }
    pub(crate) fn finish(&mut self) -> bool {
        false
    }
    pub(crate) fn read_sectors(&mut self, _sector: usize, _output: &mut [u8]) -> bool {
        false
    }
}

impl ginux_volume_service::BlockDevice for VirtioBlockBackend {
    fn read_sector(
        &mut self,
        _sector: usize,
        _output: &mut [u8; ginux_volume_format::SECTOR_SIZE],
    ) -> bool {
        false
    }
    fn write_sector(
        &mut self,
        _sector: usize,
        _input: &[u8; ginux_volume_format::SECTOR_SIZE],
    ) -> bool {
        false
    }
    fn flush(&mut self) -> bool {
        false
    }
}

pub(crate) fn discover_virtio_block() -> Option<VirtioBlockDevice> {
    None
}
pub(crate) fn discover_virtio_network() -> Option<VirtioNetworkDevice> {
    None
}
pub(crate) fn verify_parser_rejections(_device: VirtioBlockDevice) -> bool {
    false
}
pub(crate) fn verify_network_parser_rejections(_device: VirtioNetworkDevice) -> bool {
    false
}
pub(crate) fn network_function_command(_device: VirtioNetworkDevice) -> u16 {
    0
}
pub(crate) fn revoke_network_function(_device: VirtioNetworkDevice) -> bool {
    false
}
pub(crate) fn network_function_is_disabled(_device: VirtioNetworkDevice) -> bool {
    true
}
pub(crate) fn network_msix_is_disabled(_device: VirtioNetworkDevice) -> bool {
    true
}
pub(crate) fn network_device_is_reset(_device: VirtioNetworkDevice, _mapping: MmioMapping) -> bool {
    true
}
pub(crate) fn bus_master_is_disabled(_device: VirtioBlockDevice) -> bool {
    true
}
pub(crate) fn device_is_reset(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool {
    true
}
pub(crate) fn verify_network_feature_rejections(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn verify_network_queue_rejections(_init: VirtioNetworkInitialization) -> bool {
    false
}
pub(crate) fn verify_network_msix_programming_rejections(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn program_masked_network_msix_vectors(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn network_msix_vectors_are_masked(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    true
}
pub(crate) fn verify_msix_programming_rejections(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn program_masked_msix_vector(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn initialize_without_dma(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
) -> Option<VirtioBlockInitialization> {
    None
}
pub(crate) fn initialize_network_without_dma(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> Option<VirtioNetworkInitialization> {
    None
}
pub(crate) fn verify_feature_rejections(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
    _init: VirtioBlockInitialization,
) -> bool {
    false
}
pub(crate) fn verify_queue_rejections() -> bool {
    false
}
pub(crate) fn read_blank_sector_interrupt(
    _backend: &mut VirtioBlockBackend,
) -> Option<VirtioBlockRead> {
    None
}
pub(crate) fn verify_network_dma_layout() -> bool {
    false
}
pub(crate) fn verify_network_dma_layout_rejections() -> bool {
    false
}
pub(crate) fn activate_network_queues_without_io(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
    _init: VirtioNetworkInitialization,
    _dma: FrameLease,
) -> bool {
    false
}
pub(crate) fn transmit_network_probe(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
    _init: VirtioNetworkInitialization,
) -> Option<VirtioNetworkTransmit> {
    None
}
pub(crate) fn attempt_unmapped_network_receive(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
    _init: VirtioNetworkInitialization,
) -> Option<VirtioNetworkDmaFault> {
    None
}
pub(crate) fn receive_network_arp_reply(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
    _init: VirtioNetworkInitialization,
) -> Option<VirtioNetworkReceive> {
    None
}
pub(crate) fn quiesce(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool {
    false
}
pub(crate) fn read_mmio_u32(_address: usize) -> u32 {
    0
}
pub(crate) fn write_mmio_u32(_address: usize, _value: u32) {}

pub(crate) fn quiesce_isolated_network_interrupt(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _msix_mapping: MmioMapping,
    _domain: u64,
    _request: u64,
) -> bool {
    false
}
pub(crate) fn quiesce_isolated_network(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn device_active_queue_is_bound(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
    _dma_physical: u64,
) -> bool {
    false
}
pub(crate) fn quiesce_isolated_interrupt(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
    _msix_mapping: MmioMapping,
    _domain: u64,
    _request: u64,
) -> bool {
    false
}
pub(crate) fn set_msix_control_raw(_device: VirtioBlockDevice, _value: u16) {}
pub(crate) fn set_msix_entry_mask_raw(_device: VirtioBlockDevice, _index: u16, _masked: bool) {}
pub(crate) fn set_pci_command(_bus: u8, _device: u8, _function: u8, _value: u16) {}
pub(crate) fn retire_virtio_interrupt_at(_slot: usize) {}
pub(crate) fn network_arp_reply_is_valid(_frame: &[u8]) -> bool {
    false
}
pub(crate) fn activate_kernel_network_queues(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn negotiate_network(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> Option<VirtioNetworkInitialization> {
    None
}
pub(crate) fn network_queues_are_bound(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn read_common_u64(_base: usize, _offset: usize) -> u64 {
    0
}
pub(crate) fn network_dma_layout_is_valid(_init: VirtioNetworkInitialization) -> bool {
    false
}
pub(crate) fn activate_isolated_network_interrupt_queues(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _dma_physical: u64,
    _dma_virtual: usize,
    _domain: u64,
    _request: u64,
) -> bool {
    false
}
pub(crate) fn activate_isolated_network_empty_queues(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn program_masked_msix_vector_raw(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
    _index: u16,
    _address: u64,
    _data: u32,
) -> bool {
    false
}
pub(crate) fn isolated_network_interrupt_wait_ready(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _domain: u64,
    _request: u64,
    _dma_physical: u64,
) -> bool {
    false
}
pub(crate) fn complete_isolated_network_interrupt_wait(
    _device: VirtioNetworkDevice,
    _msix_mapping: MmioMapping,
    _domain: u64,
    _request: u64,
    _queue: u16,
) -> IsolatedInterruptCompletion {
    IsolatedInterruptCompletion::Failed
}
pub(crate) fn corrupt_network_service_arp_reply(_dma_physical: u64, _dma_virtual: usize) -> bool {
    false
}
pub(crate) fn advance_isolated_network_interrupt_wait(
    _domain: u64,
    _completed_request: u64,
    _next_request: u64,
) -> bool {
    false
}
pub(crate) fn install_virtio_interrupt_at(_slot: usize, _vector: u8) -> bool {
    false
}
pub(crate) fn force_next_network_wait_timeout(_domain: u64, _request: u64) -> bool {
    false
}
pub(crate) fn force_next_network_receive_wait_timeout(_domain: u64, _request: u64) -> bool {
    false
}
pub(crate) fn negotiate(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
) -> Option<VirtioBlockInitialization> {
    None
}
pub(crate) fn read_capacity(_device: VirtioBlockDevice, _mapping: MmioMapping) -> u64 {
    0
}
pub(crate) fn install_virtio_interrupt(_vector: u8) -> bool {
    false
}
pub(crate) fn prepare_read_request(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
    _sector: u64,
) -> bool {
    false
}
pub(crate) fn read_config_u16(_bus: u8, _device: u8, _function: u8, _offset: u8) -> u16 {
    0
}
pub(crate) fn network_msix_vectors_match(
    _device: VirtioNetworkDevice,
    _mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn reset(_device: VirtioBlockDevice, _mapping: MmioMapping) -> bool {
    false
}
pub(crate) fn read_config_space(_bus: u8, _device: u8, _function: u8) -> [u32; 64] {
    [0; 64]
}
pub(crate) fn memory_bar(_base: u64) -> bool {
    false
}

pub(crate) fn advance_isolated_interrupt_wait(
    _domain: u64,
    _completed_request: u64,
    _next_request: u64,
) -> bool {
    false
}
pub(crate) fn arm_isolated_device_interrupt(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
    _msix_mapping: MmioMapping,
    _apic: &super::apic::LocalApic,
    _domain: u64,
    _request: u64,
) -> bool {
    false
}
pub(crate) fn arm_isolated_network_tx_interrupt(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _msix_mapping: MmioMapping,
    _apic: &super::apic::LocalApic,
    _domain: u64,
    _request: u64,
    _receive: bool,
) -> bool {
    false
}
pub(crate) fn complete_isolated_interrupt_wait(
    _device: VirtioBlockDevice,
    _msix_mapping: MmioMapping,
    _domain: u64,
    _request: u64,
    _notified: bool,
) -> IsolatedInterruptCompletion {
    IsolatedInterruptCompletion::Failed
}
pub(crate) fn force_next_notified_wait_timeout(_domain: u64, _request: u64) -> bool {
    false
}
pub(crate) fn isolated_interrupt_wait_ready(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
    _domain: u64,
    _request: u64,
    _dma_physical: u64,
) -> bool {
    false
}
pub(crate) fn network_empty_queues_are_bound(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _dma_physical: u64,
    _require_bus_master: bool,
) -> bool {
    false
}
pub(crate) fn network_interrupt_queues_are_bound(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
    _dma_physical: u64,
    _require_bus_master: bool,
) -> bool {
    false
}
pub(crate) fn network_service_arp_exchange_is_complete(
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn network_service_arp_reuse_is_complete(
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn network_service_dhcp_exchange_is_complete(
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn network_service_egress_transmit_count_is_complete(
    _dma_physical: u64,
    _dma_virtual: usize,
    _completed: u16,
) -> bool {
    false
}
pub(crate) fn network_service_icmp_exchange_is_complete(
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn network_service_transmit_is_complete(
    _dma_physical: u64,
    _dma_virtual: usize,
) -> bool {
    false
}
pub(crate) fn prepare_network_for_isolated_service(
    _device: VirtioNetworkDevice,
    _common_mapping: MmioMapping,
) -> bool {
    false
}
pub(crate) fn queue_zero_notification_register(
    _device: VirtioBlockDevice,
    _mapping: MmioMapping,
) -> Option<u64> {
    None
}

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
struct VqDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}
#[repr(C, align(2))]
struct VqAvail {
    flags: u16,
    idx: u16,
    ring: [u16; 8],
    used_event: u16,
}
#[repr(C, align(4))]
#[derive(Clone, Copy, Default)]
struct VqUsedElem {
    id: u32,
    len: u32,
}
#[repr(C, align(4))]
struct VqUsed {
    flags: u16,
    idx: u16,
    ring: [VqUsedElem; 8],
    avail_event: u16,
}

static mut RNG_DESC: [VqDesc; 8] = [VqDesc {
    addr: 0,
    len: 0,
    flags: 0,
    next: 0,
}; 8];
static mut RNG_AVAIL: VqAvail = VqAvail {
    flags: 0,
    idx: 0,
    ring: [0; 8],
    used_event: 0,
};
static mut RNG_USED: VqUsed = VqUsed {
    flags: 0,
    idx: 0,
    ring: [VqUsedElem { id: 0, len: 0 }; 8],
    avail_event: 0,
};
static mut RNG_BUF: [u8; 16] = [0; 16];

fn mmio32(base: usize, off: usize) -> u32 {
    unsafe { core::ptr::read_volatile((base + off) as *const u32) }
}
fn mmio32w(base: usize, off: usize, v: u32) {
    unsafe { core::ptr::write_volatile((base + off) as *mut u32, v) }
}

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
        for b in RNG_BUF.iter_mut() {
            *b = 0;
        }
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
        RNG_DESC[0] = VqDesc {
            addr: core::ptr::addr_of!(RNG_BUF) as u64,
            len: RNG_BUF.len() as u32,
            flags: 2, /* WRITE */
            next: 0,
        };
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
                if unsafe { core::ptr::read_volatile(&RNG_BUF[i]) } != 0 {
                    nonzero = true;
                }
            }
            crate::serial_write("ginux: aarch64 virtio-rng bytes=");
            crate::serial_write_u64(len as u64);
            crate::serial_write(
                nonzero
                    .then_some(" nonzero=1\r\n")
                    .unwrap_or(" nonzero=0\r\n"),
            );
            // DRIVER_OK
            mmio32w(base, 0x070, status | 4);
            return len > 0;
        }
        core::hint::spin_loop();
    }
    crate::serial_write("ginux: aarch64 virtio-rng timeout\r\n");
    false
}

static mut BLK_DESC: [VqDesc; 8] = [VqDesc {
    addr: 0,
    len: 0,
    flags: 0,
    next: 0,
}; 8];
static mut BLK_AVAIL: VqAvail = VqAvail {
    flags: 0,
    idx: 0,
    ring: [0; 8],
    used_event: 0,
};
static mut BLK_USED: VqUsed = VqUsed {
    flags: 0,
    idx: 0,
    ring: [VqUsedElem { id: 0, len: 0 }; 8],
    avail_event: 0,
};
#[repr(C)]
struct BlkReq {
    ty: u32,
    reserved: u32,
    sector: u64,
}
static mut BLK_REQ: BlkReq = BlkReq {
    ty: 0,
    reserved: 0,
    sector: 0,
};
static mut BLK_DATA: [u8; 512] = [0; 512];
static mut BLK_STATUS: [u8; 1] = [0xFF];

fn bar_read8(address: usize) -> u8 {
    unsafe { core::ptr::read_volatile(address as *const u8) }
}
fn bar_read16(address: usize) -> u16 {
    unsafe { core::ptr::read_volatile(address as *const u16) }
}
fn bar_read32(address: usize) -> u32 {
    unsafe { core::ptr::read_volatile(address as *const u32) }
}
fn bar_write8(address: usize, value: u8) {
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}
fn bar_write16(address: usize, value: u16) {
    unsafe { core::ptr::write_volatile(address as *mut u16, value) }
}
fn bar_write32(address: usize, value: u32) {
    unsafe { core::ptr::write_volatile(address as *mut u32, value) }
}
fn bar_write64(address: usize, value: u64) {
    bar_write32(address, value as u32);
    bar_write32(address + 4, (value >> 32) as u32);
}

/// Virtio block transport: legacy-free virtio-mmio or virtio-pci modern
/// capabilities. The PCI variant reaches the ESP that UEFI booted from.
enum BlkTransport {
    Mmio { base: usize },
    Pci(super::pcie::VirtioPci),
}

impl BlkTransport {
    fn status(&self) -> u32 {
        match self {
            Self::Mmio { base } => mmio32(*base, 0x070),
            Self::Pci(pci) => bar_read8(pci.common_address() + 0x14) as u32,
        }
    }
    fn set_status(&self, value: u32) {
        match self {
            Self::Mmio { base } => mmio32w(*base, 0x070, value),
            Self::Pci(pci) => bar_write8(pci.common_address() + 0x14, value as u8),
        }
    }
    fn device_features(&self, select: u32) -> u32 {
        match self {
            Self::Mmio { base } => {
                mmio32w(*base, 0x014, select);
                mmio32(*base, 0x010)
            }
            Self::Pci(pci) => {
                bar_write32(pci.common_address(), select);
                bar_read32(pci.common_address() + 4)
            }
        }
    }
    fn set_driver_features(&self, select: u32, value: u32) {
        match self {
            Self::Mmio { base } => {
                mmio32w(*base, 0x024, select);
                mmio32w(*base, 0x020, value);
            }
            Self::Pci(pci) => {
                bar_write32(pci.common_address() + 8, select);
                bar_write32(pci.common_address() + 12, value);
            }
        }
    }
    fn select_queue(&self, queue: u16) {
        match self {
            Self::Mmio { base } => mmio32w(*base, 0x030, queue as u32),
            Self::Pci(pci) => bar_write16(pci.common_address() + 0x16, queue),
        }
    }
    fn queue_size_max(&self) -> u32 {
        match self {
            Self::Mmio { base } => mmio32(*base, 0x034),
            Self::Pci(pci) => bar_read16(pci.common_address() + 0x18) as u32,
        }
    }
    fn set_queue_size(&self, size: u32) {
        match self {
            Self::Mmio { base } => mmio32w(*base, 0x038, size),
            Self::Pci(pci) => bar_write16(pci.common_address() + 0x18, size as u16),
        }
    }
    fn set_msix_vector(&self, vector: Option<u16>) {
        if let Self::Pci(pci) = self {
            let common = pci.common_address();
            bar_write16(common + 0x10, 0xffff); // config vector
            bar_write16(common + 0x1a, vector.unwrap_or(0xffff)); // queue 0 vector
        }
    }
    fn set_queue_addresses(&self, desc: u64, avail: u64, used: u64) {
        match self {
            Self::Mmio { base } => {
                mmio32w(*base, 0x080, desc as u32);
                mmio32w(*base, 0x084, (desc >> 32) as u32);
                mmio32w(*base, 0x090, avail as u32);
                mmio32w(*base, 0x094, (avail >> 32) as u32);
                mmio32w(*base, 0x0a0, used as u32);
                mmio32w(*base, 0x0a4, (used >> 32) as u32);
            }
            Self::Pci(pci) => {
                let common = pci.common_address();
                bar_write64(common + 0x20, desc);
                bar_write64(common + 0x28, avail);
                bar_write64(common + 0x30, used);
            }
        }
    }
    fn set_queue_ready(&self) {
        match self {
            Self::Mmio { base } => mmio32w(*base, 0x044, 1),
            Self::Pci(pci) => bar_write16(pci.common_address() + 0x1c, 1),
        }
    }
    fn notify(&self, queue: u16) {
        match self {
            Self::Mmio { base } => mmio32w(*base, 0x050, queue as u32),
            Self::Pci(pci) => {
                let offset = bar_read16(pci.common_address() + 0x1e);
                bar_write16(pci.notify_address(offset), queue);
            }
        }
    }
    fn acknowledge_interrupt(&self) {
        match self {
            Self::Mmio { base } => {
                let _ = mmio32(*base, 0x060);
                mmio32w(*base, 0x064, 1);
            }
            Self::Pci(pci) => {
                let _ = bar_read8(pci.isr_address());
            }
        }
    }
}

/// A virtio block device with queue 0 configured. Only one instance may be
/// active at a time because the request rings are static bring-up storage.
pub(crate) struct VirtioBlk {
    transport: BlkTransport,
    queue_size: u16,
    interrupt_driven: bool,
}

static BLK_MSIX_LPI: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static BLK_COMPLETION: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Called from the IRQ path for every delivered LPI.
pub(crate) fn notify_lpi(irq: u32) {
    if irq as u64 == BLK_MSIX_LPI.load(core::sync::atomic::Ordering::Relaxed) {
        BLK_COMPLETION.store(true, core::sync::atomic::Ordering::Release);
    }
}

impl VirtioBlk {
    fn init(transport: BlkTransport) -> Option<Self> {
        Self::init_with_vector(transport, None)
    }

    fn init_with_vector(transport: BlkTransport, msix_vector: Option<u16>) -> Option<Self> {
        transport.set_status(0);
        transport.set_status(1); // ACKNOWLEDGE
        transport.set_status(1 | 2); // + DRIVER
        let features_high = transport.device_features(1);
        if features_high & 1 == 0 {
            crate::serial_write("ginux: aarch64 virtio-blk VERSION_1 unavailable\r\n");
            transport.set_status(128);
            return None;
        }
        transport.set_driver_features(1, 1); // VIRTIO_F_VERSION_1
        let _features_low = transport.device_features(0);
        transport.set_driver_features(0, 0);
        let mut status = 1u32 | 2 | 8; // + FEATURES_OK
        transport.set_status(status);
        if transport.status() & 8 == 0 {
            crate::serial_write("ginux: aarch64 virtio-blk features not ok\r\n");
            transport.set_status(128);
            return None;
        }
        status |= 4; // DRIVER_OK
        transport.set_status(status);
        transport.select_queue(0);
        let queue_max = transport.queue_size_max();
        if queue_max == 0 {
            crate::serial_write("ginux: aarch64 virtio-blk no queue\r\n");
            return None;
        }
        let queue_size = core::cmp::min(queue_max, 8) as u16;
        transport.set_queue_size(queue_size as u32);
        transport.set_msix_vector(msix_vector);
        unsafe {
            BLK_USED.idx = 0;
            BLK_AVAIL.idx = 0;
            BLK_AVAIL.flags = 0;
            BLK_STATUS[0] = 0xFF;
            let desc = core::ptr::addr_of!(BLK_DESC) as u64;
            let avail = core::ptr::addr_of!(BLK_AVAIL) as u64;
            let used = core::ptr::addr_of!(BLK_USED) as u64;
            transport.set_queue_addresses(desc, avail, used);
            transport.set_queue_ready();
        }
        Some(Self {
            transport,
            queue_size,
            interrupt_driven: msix_vector.is_some(),
        })
    }

    /// Resets the device so its queue stops referencing the shared rings.
    fn reset(&mut self) {
        self.transport.set_status(0);
    }

    /// Reads one 512-byte sector and returns true when the device reported
    /// success.
    fn read_block(&mut self, sector: u64, output: &mut [u8; 512]) -> bool {
        unsafe {
            BLK_REQ = BlkReq {
                ty: 0,
                reserved: 0,
                sector,
            };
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
            if self.interrupt_driven {
                BLK_COMPLETION.store(false, core::sync::atomic::Ordering::Release);
            }
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            let target = BLK_AVAIL.idx.wrapping_add(1);
            BLK_AVAIL.idx = target;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            self.transport.notify(0);
            if self.interrupt_driven {
                // Completion must be signalled by the MSI-X interrupt.
                let mut interrupted = false;
                for _ in 0..10_000_000u32 {
                    if BLK_COMPLETION.swap(false, core::sync::atomic::Ordering::AcqRel) {
                        interrupted = true;
                        break;
                    }
                    core::hint::spin_loop();
                }
                if !interrupted || core::ptr::read_volatile(&BLK_USED.idx) != target {
                    return false;
                }
            } else {
                for _ in 0..10_000_000u32 {
                    if core::ptr::read_volatile(&BLK_USED.idx) == target {
                        break;
                    }
                    core::hint::spin_loop();
                }
                if core::ptr::read_volatile(&BLK_USED.idx) != target {
                    return false;
                }
            }
            self.transport.acknowledge_interrupt();
            if core::ptr::read_volatile(&BLK_STATUS[0]) != 0 {
                return false;
            }
            output.copy_from_slice(&*core::ptr::addr_of!(BLK_DATA));
            return true;
        }
        crate::serial_write("ginux: aarch64 virtio-blk timeout used=");
        crate::serial_write_u64(unsafe { core::ptr::read_volatile(&BLK_USED.idx) } as u64);
        crate::serial_write(" avail=");
        crate::serial_write_u64(unsafe { BLK_AVAIL.idx } as u64);
        crate::serial_write("\r\n");
        false
    }
}

impl super::fat::SectorReader for VirtioBlk {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; 512]) -> bool {
        self.read_block(lba, out)
    }
}

fn mmio_block_device() -> Option<VirtioBlk> {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    for index in 0..32usize {
        let base = BASE0 + index * STRIDE;
        if mmio32(base, 0x000) == 0x7472_6976 && mmio32(base, 0x008) == 2 {
            if let Some(device) = VirtioBlk::init(BlkTransport::Mmio { base }) {
                return Some(device);
            }
        }
    }
    None
}

fn pci_block_device() -> Option<VirtioBlk> {
    VirtioBlk::init(BlkTransport::Pci(super::pcie::find_virtio_block()?))
}

pub(crate) fn virtio_blk_smoke() -> bool {
    let Some(mut device) = mmio_block_device() else {
        crate::serial_write("ginux: aarch64 virtio-blk not found\r\n");
        return false;
    };
    let mut data = [0u8; 512];
    let ok = device.read_block(0, &mut data);
    device.reset();
    crate::serial_write("ginux: aarch64 virtio-blk status=");
    crate::serial_write_u64(if ok { 0 } else { 1 });
    crate::serial_write("\r\n");
    ok
}

fn read_fat_file<R: super::fat::SectorReader>(
    reader: &mut R,
    name: &[u8; 11],
    output: &mut [u8],
) -> Option<usize> {
    let mut volume = super::fat::FatVolume::mount(reader)?;
    crate::serial_write("ginux: aarch64 FAT type=");
    crate::serial_write_u64(volume.fat_type() as u64);
    crate::serial_write("\r\n");
    let (cluster, size) = volume.find_file(reader, name)?;
    if size as usize > output.len() {
        return None;
    }
    volume.read_file(reader, cluster, size, output)
}

/// Programs two virtio-pci MSI-X vectors to distinct ITS event IDs and proves
/// each real device interrupt is delivered as its own LPI with interrupt-driven
/// block completion.
pub(crate) fn virtio_pci_msix_smoke() -> bool {
    // GITS_TRANSLATER is at ITS base + 0x10000 (translation frame) + 0x40.
    const GITS_TRANSLATER: u64 = 0x0809_0040;
    const BASE_LPI: u64 = 8193;
    let Some(pci) = super::pcie::find_virtio_block() else {
        crate::serial_write("ginux: aarch64 MSI-X no PCI function\r\n");
        return false;
    };
    let Some((table_address, entries)) = pci.msix_table() else {
        crate::serial_write("ginux: aarch64 MSI-X no capability\r\n");
        return false;
    };
    if entries < 2
        || !crate::arch::current::paging::map_identity_device_range(table_address, 0x1000)
    {
        crate::serial_write("ginux: aarch64 MSI-X table unavailable\r\n");
        return false;
    }
    let mut programmed = true;
    for vector in 0..2u16 {
        programmed &= pci.program_msix_entry(vector, GITS_TRANSLATER, vector as u32);
    }
    if !programmed || !pci.set_msix_enabled(true) {
        crate::serial_write("ginux: aarch64 MSI-X programming failed\r\n");
        return false;
    }

    let mut reads = [false; 2];
    let mut lpIs = [0u64; 2];
    for vector in 0..2u16 {
        BLK_MSIX_LPI.store(
            BASE_LPI + vector as u64,
            core::sync::atomic::Ordering::Relaxed,
        );
        let Some(mut device) = VirtioBlk::init_with_vector(BlkTransport::Pci(pci), Some(vector))
        else {
            break;
        };
        let mut data = [0u8; 512];
        reads[vector as usize] = device.read_block(0, &mut data);
        lpIs[vector as usize] = super::gic::lpi_last();
        device.reset();
    }
    let _ = pci.set_msix_enabled(false);
    crate::serial_write("ginux: aarch64 MSI-X vector0 read=");
    crate::serial_write_u64(if reads[0] { 1 } else { 0 });
    crate::serial_write(" lpi=");
    crate::serial_write_u64(lpIs[0]);
    crate::serial_write(" vector1 read=");
    crate::serial_write_u64(if reads[1] { 1 } else { 0 });
    crate::serial_write(" lpi=");
    crate::serial_write_u64(lpIs[1]);
    crate::serial_write("\r\n");
    if reads[0] && reads[1] && lpIs[0] == BASE_LPI && lpIs[1] == BASE_LPI + 1 {
        crate::serial_write("ginux: aarch64 MSI-X LPI OK\r\n");
        true
    } else {
        crate::serial_write("ginux: aarch64 MSI-X LPI FAIL\r\n");
        false
    }
}

/// Reads a short-named file from the first FAT volume (virtio-mmio or
/// virtio-pci) that contains it.
pub(crate) fn load_file_from_fat_disk(name: &[u8; 11], output: &mut [u8]) -> Option<usize> {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    for index in 0..32usize {
        let base = BASE0 + index * STRIDE;
        if mmio32(base, 0x000) != 0x7472_6976 || mmio32(base, 0x008) != 2 {
            continue;
        }
        let Some(mut device) = VirtioBlk::init(BlkTransport::Mmio { base }) else {
            continue;
        };
        let result = read_fat_file(&mut device, name, output);
        device.reset();
        if let Some(length) = result {
            crate::serial_write("ginux: aarch64 FAT transport=mmio\r\n");
            return Some(length);
        }
    }
    if let Some(mut device) = pci_block_device() {
        let result = read_fat_file(&mut device, name, output);
        device.reset();
        if let Some(length) = result {
            crate::serial_write("ginux: aarch64 FAT transport=pci\r\n");
            return Some(length);
        }
    }
    None
}

static mut NET_RX_DESC: [VqDesc; 8] = [VqDesc {
    addr: 0,
    len: 0,
    flags: 0,
    next: 0,
}; 8];
static mut NET_RX_AVAIL: VqAvail = VqAvail {
    flags: 0,
    idx: 0,
    ring: [0; 8],
    used_event: 0,
};
static mut NET_RX_USED: VqUsed = VqUsed {
    flags: 0,
    idx: 0,
    ring: [VqUsedElem { id: 0, len: 0 }; 8],
    avail_event: 0,
};
static mut NET_RX_BUFS: [[u8; 2048]; 4] = [[0; 2048]; 4];
static mut NET_TX_DESC: [VqDesc; 8] = [VqDesc {
    addr: 0,
    len: 0,
    flags: 0,
    next: 0,
}; 8];
static mut NET_TX_AVAIL: VqAvail = VqAvail {
    flags: 0,
    idx: 0,
    ring: [0; 8],
    used_event: 0,
};
static mut NET_TX_USED: VqUsed = VqUsed {
    flags: 0,
    idx: 0,
    ring: [VqUsedElem { id: 0, len: 0 }; 8],
    avail_event: 0,
};
static mut NET_TX: [u8; 64] = [0; 64];

fn mmio8(base: usize, offset: usize) -> u8 {
    unsafe { core::ptr::read_volatile((base + offset) as *const u8) }
}

/// Brings up the virtio-net RX/TX queues and performs a real ARP exchange
/// with the QEMU user-network gateway (10.0.2.2), proving RX delivery.
pub(crate) fn virtio_net_smoke() -> bool {
    const BASE0: usize = 0x0a00_0000;
    const STRIDE: usize = 0x200;
    // With VIRTIO_F_VERSION_1 the header is virtio_net_hdr_mrg_rxbuf
    // (12 bytes) even when MRG_RXBUF is not negotiated.
    const HEADER: usize = 12;
    let mut base = 0usize;
    for i in 0..32usize {
        let b = BASE0 + i * STRIDE;
        if mmio32(b, 0x000) == 0x7472_6976 && mmio32(b, 0x008) == 1 {
            base = b;
            break;
        }
    }
    if base == 0 {
        crate::serial_write("ginux: aarch64 virtio-net not found\r\n");
        return false;
    }
    if mmio32(base, 0x004) != 2 {
        crate::serial_write("ginux: aarch64 virtio-net unsupported version\r\n");
        return false;
    }

    // Negotiate VIRTIO_F_VERSION_1 and VIRTIO_NET_F_MAC.
    mmio32w(base, 0x070, 0);
    mmio32w(base, 0x070, 1);
    mmio32w(base, 0x070, 1 | 2);
    mmio32w(base, 0x014, 0);
    let features_low = mmio32(base, 0x010);
    mmio32w(base, 0x014, 1);
    let features_high = mmio32(base, 0x010);
    mmio32w(base, 0x024, 1);
    mmio32w(base, 0x020, features_high & 1); // VERSION_1
    mmio32w(base, 0x024, 0);
    mmio32w(base, 0x020, features_low & (1 << 5)); // MAC
    let mut status = 1u32 | 2 | 8;
    mmio32w(base, 0x070, status);
    if (mmio32(base, 0x070) & 8) == 0 {
        crate::serial_write("ginux: aarch64 virtio-net features not ok\r\n");
        mmio32w(base, 0x070, 128);
        return false;
    }

    let mut mac = [0u8; 6];
    for (index, byte) in mac.iter_mut().enumerate() {
        *byte = mmio8(base, 0x100 + index);
    }
    if mac == [0; 6] {
        mac = [0x02, 0x00, 0x00, 0x00, 0x00, 0x01];
    }

    let mut rx_posted = 0usize;
    unsafe {
        // RX queue 0: post four writable buffers.
        mmio32w(base, 0x030, 0);
        let queue_max = mmio32(base, 0x034);
        if queue_max == 0 {
            crate::serial_write("ginux: aarch64 virtio-net no rx queue\r\n");
            return false;
        }
        let queue_size = core::cmp::min(queue_max, 8);
        mmio32w(base, 0x038, queue_size);
        NET_RX_USED.idx = 0;
        NET_RX_AVAIL.idx = 0;
        NET_RX_AVAIL.flags = 0;
        rx_posted = core::cmp::min(queue_size as usize, NET_RX_BUFS.len());
        for index in 0..rx_posted {
            for byte in NET_RX_BUFS[index].iter_mut() {
                *byte = 0;
            }
            NET_RX_DESC[index] = VqDesc {
                addr: core::ptr::addr_of!(NET_RX_BUFS[index]) as u64,
                len: NET_RX_BUFS[index].len() as u32,
                flags: 2, // device-writable
                next: 0,
            };
            NET_RX_AVAIL.ring[index] = index as u16;
        }
        let desc = core::ptr::addr_of!(NET_RX_DESC) as u64;
        let avail = core::ptr::addr_of!(NET_RX_AVAIL) as u64;
        let used = core::ptr::addr_of!(NET_RX_USED) as u64;
        mmio32w(base, 0x080, desc as u32);
        mmio32w(base, 0x084, (desc >> 32) as u32);
        mmio32w(base, 0x090, avail as u32);
        mmio32w(base, 0x094, (avail >> 32) as u32);
        mmio32w(base, 0x0a0, used as u32);
        mmio32w(base, 0x0a4, (used >> 32) as u32);
        mmio32w(base, 0x044, 1);

        // TX queue 1.
        mmio32w(base, 0x030, 1);
        let queue_max = mmio32(base, 0x034);
        if queue_max == 0 {
            crate::serial_write("ginux: aarch64 virtio-net no tx queue\r\n");
            return false;
        }
        let queue_size = core::cmp::min(queue_max, 8);
        mmio32w(base, 0x038, queue_size);
        NET_TX_USED.idx = 0;
        NET_TX_AVAIL.idx = 0;
        NET_TX_AVAIL.flags = 0;
        let desc = core::ptr::addr_of!(NET_TX_DESC) as u64;
        let avail = core::ptr::addr_of!(NET_TX_AVAIL) as u64;
        let used = core::ptr::addr_of!(NET_TX_USED) as u64;
        mmio32w(base, 0x080, desc as u32);
        mmio32w(base, 0x084, (desc >> 32) as u32);
        mmio32w(base, 0x090, avail as u32);
        mmio32w(base, 0x094, (avail >> 32) as u32);
        mmio32w(base, 0x0a0, used as u32);
        mmio32w(base, 0x0a4, (used >> 32) as u32);
        mmio32w(base, 0x044, 1);

        // Valid ARP request for 10.0.2.2 from 10.0.2.15.
        let frame = &mut NET_TX;
        for byte in frame.iter_mut() {
            *byte = 0;
        }
        let ethernet = HEADER;
        frame[ethernet..ethernet + 6].copy_from_slice(&[0xff; 6]);
        frame[ethernet + 6..ethernet + 12].copy_from_slice(&mac);
        frame[ethernet + 12] = 0x08;
        frame[ethernet + 13] = 0x06;
        frame[ethernet + 14] = 0x00;
        frame[ethernet + 15] = 0x01;
        frame[ethernet + 16] = 0x08;
        frame[ethernet + 17] = 0x00;
        frame[ethernet + 18] = 6;
        frame[ethernet + 19] = 4;
        frame[ethernet + 20] = 0x00;
        frame[ethernet + 21] = 0x01; // request
        frame[ethernet + 22..ethernet + 28].copy_from_slice(&mac);
        frame[ethernet + 28..ethernet + 32].copy_from_slice(&[10, 0, 2, 15]);
        frame[ethernet + 38..ethernet + 42].copy_from_slice(&[10, 0, 2, 2]);
        NET_TX_DESC[0] = VqDesc {
            addr: core::ptr::addr_of!(NET_TX) as u64,
            len: (HEADER + 42) as u32,
            flags: 0,
            next: 0,
        };
        NET_TX_AVAIL.ring[0] = 0;

        status |= 4; // DRIVER_OK
        mmio32w(base, 0x070, status);
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        NET_RX_AVAIL.idx = rx_posted as u16;
        NET_TX_AVAIL.idx = 1;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        mmio32w(base, 0x050, 0); // notify RX
        mmio32w(base, 0x050, 1); // notify TX
    }

    let mut mac_value = 0u64;
    for byte in mac {
        mac_value = (mac_value << 8) | byte as u64;
    }
    crate::serial_write("ginux: aarch64 virtio-net mac=");
    crate::serial_write_u64(mac_value);
    crate::serial_write(" rx buffers=");
    crate::serial_write_u64(rx_posted as u64);
    crate::serial_write("\r\n");

    for _ in 0..10_000_000u32 {
        if unsafe { core::ptr::read_volatile(&NET_TX_USED.idx) } >= 1 {
            break;
        }
        core::hint::spin_loop();
    }
    crate::serial_write("ginux: aarch64 virtio-net tx used=");
    crate::serial_write_u64(unsafe { core::ptr::read_volatile(&NET_TX_USED.idx) } as u64);
    crate::serial_write("\r\n");

    // Wait for the ARP reply in the RX used ring.
    let mut rx_length = 0u32;
    let mut rx_id = 0usize;
    for _ in 0..20_000_000u32 {
        let used = unsafe { core::ptr::read_volatile(&NET_RX_USED.idx) };
        if used >= 1 {
            rx_id = unsafe { core::ptr::read_volatile(&NET_RX_USED.ring[0].id) } as usize;
            rx_length = unsafe { core::ptr::read_volatile(&NET_RX_USED.ring[0].len) };
            break;
        }
        core::hint::spin_loop();
    }

    let mut reply_ok = false;
    let mut sender_ip = [0u8; 4];
    if rx_id < 4 && rx_length as usize >= HEADER + 42 {
        let frame = unsafe {
            &NET_RX_BUFS[rx_id][HEADER..(rx_length as usize).min(NET_RX_BUFS[rx_id].len())]
        };
        if frame[12] == 0x08 && frame[13] == 0x06 && frame[20] == 0x00 && frame[21] == 0x02 {
            sender_ip.copy_from_slice(&frame[28..32]);
            reply_ok = sender_ip == [10, 0, 2, 2] && &frame[38..42] == b"\x0a\x00\x02\x0f";
        }
    }

    crate::serial_write("ginux: aarch64 virtio-net rx used=");
    crate::serial_write_u64(unsafe { core::ptr::read_volatile(&NET_RX_USED.idx) } as u64);
    crate::serial_write(" len=");
    crate::serial_write_u64(rx_length as u64);
    crate::serial_write("\r\n");
    if reply_ok {
        crate::serial_write("ginux: aarch64 virtio-net ARP OK\n");
    } else {
        crate::serial_write("ginux: aarch64 virtio-net ARP FAIL\n");
    }
    reply_ok
}
