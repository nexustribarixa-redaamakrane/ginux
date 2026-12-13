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
    let mut lp_is = [0u64; 2];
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
        lp_is[vector as usize] = super::gic::lpi_last();
        device.reset();
    }
    let _ = pci.set_msix_enabled(false);
    crate::serial_write("ginux: aarch64 MSI-X vector0 read=");
    crate::serial_write_u64(if reads[0] { 1 } else { 0 });
    crate::serial_write(" lpi=");
    crate::serial_write_u64(lp_is[0]);
    crate::serial_write(" vector1 read=");
    crate::serial_write_u64(if reads[1] { 1 } else { 0 });
    crate::serial_write(" lpi=");
    crate::serial_write_u64(lp_is[1]);
    crate::serial_write("\r\n");
    if reads[0] && reads[1] && lp_is[0] == BASE_LPI && lp_is[1] == BASE_LPI + 1 {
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
static mut NET_RX_BUFS: [[u8; 2048]; 8] = [[0; 2048]; 8];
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
static mut NET_TX: [u8; 2048] = [0; 2048];

fn mmio8(base: usize, offset: usize) -> u8 {
    unsafe { core::ptr::read_volatile((base + offset) as *const u8) }
}

/// With VIRTIO_F_VERSION_1 the header is virtio_net_hdr_mrg_rxbuf (12 bytes)
/// even when MRG_RXBUF is not negotiated.
const NET_HEADER: usize = 12;

struct VirtioNet {
    base: usize,
    queue_size: u16,
    received: u16,
    mac: [u8; 6],
}

impl VirtioNet {
    fn init() -> Option<Self> {
        const BASE0: usize = 0x0a00_0000;
        const STRIDE: usize = 0x200;
        let mut base = 0usize;
        for index in 0..32usize {
            let candidate = BASE0 + index * STRIDE;
            if mmio32(candidate, 0x000) == 0x7472_6976 && mmio32(candidate, 0x008) == 1 {
                base = candidate;
                break;
            }
        }
        if base == 0 {
            crate::serial_write("ginux: aarch64 virtio-net not found\r\n");
            return None;
        }
        if mmio32(base, 0x004) != 2 {
            crate::serial_write("ginux: aarch64 virtio-net unsupported version\r\n");
            return None;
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
            return None;
        }

        let mut mac = [0u8; 6];
        for (index, byte) in mac.iter_mut().enumerate() {
            *byte = mmio8(base, 0x100 + index);
        }
        if mac == [0; 6] {
            mac = [0x02, 0x00, 0x00, 0x00, 0x00, 0x01];
        }

        let queue_size;
        unsafe {
            // RX queue 0.
            mmio32w(base, 0x030, 0);
            let queue_max = mmio32(base, 0x034);
            if queue_max == 0 {
                crate::serial_write("ginux: aarch64 virtio-net no rx queue\r\n");
                return None;
            }
            queue_size = core::cmp::min(queue_max, 8) as u16;
            mmio32w(base, 0x038, queue_size as u32);
            NET_RX_USED.idx = 0;
            NET_RX_AVAIL.idx = 0;
            NET_RX_AVAIL.flags = 0;
            let buffers = core::cmp::min(queue_size as usize, NET_RX_BUFS.len());
            for index in 0..buffers {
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
                return None;
            }
            mmio32w(base, 0x038, core::cmp::min(queue_max, 8));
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

            status |= 4; // DRIVER_OK
            mmio32w(base, 0x070, status);
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            NET_RX_AVAIL.idx = buffers as u16;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            mmio32w(base, 0x050, 0); // notify RX
        }
        Some(Self {
            base,
            queue_size,
            received: 0,
            mac,
        })
    }

    /// Sends one Ethernet frame (a 12-byte virtio header is prepended) and
    /// waits for the device to retire it.
    fn transmit(&mut self, frame: &[u8]) -> bool {
        if frame.len() + NET_HEADER > unsafe { NET_TX.len() } {
            return false;
        }
        unsafe {
            for byte in NET_TX.iter_mut() {
                *byte = 0;
            }
            NET_TX[NET_HEADER..NET_HEADER + frame.len()].copy_from_slice(frame);
            NET_TX_DESC[0] = VqDesc {
                addr: core::ptr::addr_of!(NET_TX) as u64,
                len: (NET_HEADER + frame.len()) as u32,
                flags: 0,
                next: 0,
            };
            let slot = (NET_TX_AVAIL.idx % self.queue_size) as usize;
            NET_TX_AVAIL.ring[slot] = 0;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            let target = NET_TX_AVAIL.idx.wrapping_add(1);
            NET_TX_AVAIL.idx = target;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            mmio32w(self.base, 0x050, 1); // notify TX
            for _ in 0..10_000_000u32 {
                if core::ptr::read_volatile(&NET_TX_USED.idx) >= target {
                    return true;
                }
                core::hint::spin_loop();
            }
        }
        false
    }

    /// Receives one Ethernet frame into `output`, or returns `None` on
    /// timeout. Each posted RX buffer is consumed once.
    fn receive(&mut self, timeout: u32, output: &mut [u8]) -> Option<usize> {
        unsafe {
            for _ in 0..timeout {
                let used = core::ptr::read_volatile(&NET_RX_USED.idx);
                if used > self.received {
                    let index = (self.received as usize) % self.queue_size as usize;
                    let id = core::ptr::read_volatile(&NET_RX_USED.ring[index].id) as usize;
                    let length = core::ptr::read_volatile(&NET_RX_USED.ring[index].len) as usize;
                    self.received = self.received.wrapping_add(1);
                    if id < NET_RX_BUFS.len() && length > NET_HEADER {
                        let frame_length =
                            (length - NET_HEADER).min(NET_RX_BUFS[id].len() - NET_HEADER);
                        let copied = frame_length.min(output.len());
                        output[..copied]
                            .copy_from_slice(&NET_RX_BUFS[id][NET_HEADER..NET_HEADER + copied]);
                        // Re-post the buffer so RX keeps flowing.
                        let slot = (NET_RX_AVAIL.idx % self.queue_size) as usize;
                        NET_RX_AVAIL.ring[slot] = id as u16;
                        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
                        NET_RX_AVAIL.idx = NET_RX_AVAIL.idx.wrapping_add(1);
                        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
                        mmio32w(self.base, 0x050, 0);
                        return Some(copied);
                    }
                    continue;
                }
                core::hint::spin_loop();
            }
        }
        None
    }

    fn reset(&mut self) {
        mmio32w(self.base, 0x070, 0);
    }
}

/// Internet checksum over big-endian 16-bit words.
fn net_checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    let mut index = 0usize;
    while index + 1 < data.len() {
        sum += u16::from_be_bytes([data[index], data[index + 1]]) as u32;
        index += 2;
    }
    if index < data.len() {
        sum += (data[index] as u32) << 8;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn net_write_u16(buffer: &mut [u8], offset: usize, value: u16) {
    buffer[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
}

fn net_write_u32(buffer: &mut [u8], offset: usize, value: u32) {
    buffer[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

fn build_arp_request(frame: &mut [u8], mac: [u8; 6], local: [u8; 4], target: [u8; 4]) -> usize {
    for byte in frame.iter_mut() {
        *byte = 0;
    }
    frame[0..6].copy_from_slice(&[0xff; 6]);
    frame[6..12].copy_from_slice(&mac);
    net_write_u16(frame, 12, 0x0806);
    net_write_u16(frame, 14, 1); // htype
    net_write_u16(frame, 16, 0x0800); // ptype
    frame[18] = 6;
    frame[19] = 4;
    net_write_u16(frame, 20, 1); // request
    frame[22..28].copy_from_slice(&mac);
    frame[28..32].copy_from_slice(&local);
    frame[38..42].copy_from_slice(&target);
    42
}

/// Builds an ICMP echo request inside an IPv4/Ethernet frame.
fn build_icmp_echo(
    frame: &mut [u8],
    mac: [u8; 6],
    destination_mac: [u8; 6],
    local: [u8; 4],
    destination: [u8; 4],
    sequence: u16,
) -> usize {
    const PAYLOAD: &[u8] = b"ginux-ping";
    let icmp_length = 8 + PAYLOAD.len();
    let total_length = 20 + icmp_length;
    for byte in frame[..14 + total_length].iter_mut() {
        *byte = 0;
    }
    frame[0..6].copy_from_slice(&destination_mac);
    frame[6..12].copy_from_slice(&mac);
    net_write_u16(frame, 12, 0x0800);

    let ip = 14;
    frame[ip] = 0x45;
    net_write_u16(frame, ip + 2, total_length as u16);
    net_write_u16(frame, ip + 4, 0x0001); // identification
    frame[ip + 8] = 64; // TTL
    frame[ip + 9] = 1; // ICMP
    frame[ip + 12..ip + 16].copy_from_slice(&local);
    frame[ip + 16..ip + 20].copy_from_slice(&destination);
    let header_checksum = net_checksum(&frame[ip..ip + 20]);
    net_write_u16(frame, ip + 10, header_checksum);

    let icmp = ip + 20;
    frame[icmp] = 8; // echo request
    net_write_u16(frame, icmp + 4, 0x1234); // identifier
    net_write_u16(frame, icmp + 6, sequence);
    frame[icmp + 8..icmp + 8 + PAYLOAD.len()].copy_from_slice(PAYLOAD);
    let icmp_checksum = net_checksum(&frame[icmp..icmp + icmp_length]);
    net_write_u16(frame, icmp + 2, icmp_checksum);
    14 + total_length
}

fn parse_arp_reply(frame: &[u8], expected_sender: [u8; 4]) -> Option<[u8; 6]> {
    if frame.len() < 42 || frame[12..14] != [0x08, 0x06] {
        return None;
    }
    if frame[20..22] != [0x00, 0x02] || frame[28..32] != expected_sender {
        return None;
    }
    let mut mac = [0u8; 6];
    mac.copy_from_slice(&frame[22..28]);
    Some(mac)
}

fn parse_icmp_reply(frame: &[u8], expected_source: [u8; 4], sequence: u16) -> bool {
    if frame.len() < 14 + 20 + 8 || frame[12..14] != [0x08, 0x00] {
        return false;
    }
    let header_length = ((frame[14] & 0xf) as usize) * 4;
    if header_length < 20 || frame[23] != 1 {
        return false;
    }
    if frame[26..30] != expected_source {
        return false;
    }
    let icmp = 14 + header_length;
    if frame.len() < icmp + 8 || frame[icmp] != 0 || frame[icmp + 1] != 0 {
        return false;
    }
    let identifier = u16::from_be_bytes([frame[icmp + 4], frame[icmp + 5]]);
    let received = u16::from_be_bytes([frame[icmp + 6], frame[icmp + 7]]);
    identifier == 0x1234 && received == sequence
}

/// Builds an Ethernet/IPv4/UDP frame. The UDP checksum is left zero, which
/// IPv4 explicitly permits.
fn build_udp(
    frame: &mut [u8],
    mac: [u8; 6],
    destination_mac: [u8; 6],
    source_ip: [u8; 4],
    destination_ip: [u8; 4],
    source_port: u16,
    destination_port: u16,
    payload: &[u8],
) -> Option<usize> {
    let udp_length = 8 + payload.len();
    let total_length = 20 + udp_length;
    if frame.len() < 14 + total_length {
        return None;
    }
    for byte in frame[..14 + total_length].iter_mut() {
        *byte = 0;
    }
    frame[0..6].copy_from_slice(&destination_mac);
    frame[6..12].copy_from_slice(&mac);
    net_write_u16(frame, 12, 0x0800);
    let ip = 14;
    frame[ip] = 0x45;
    net_write_u16(frame, ip + 2, total_length as u16);
    net_write_u16(frame, ip + 4, 0x0002);
    frame[ip + 8] = 64;
    frame[ip + 9] = 17; // UDP
    frame[ip + 12..ip + 16].copy_from_slice(&source_ip);
    frame[ip + 16..ip + 20].copy_from_slice(&destination_ip);
    let header_checksum = net_checksum(&frame[ip..ip + 20]);
    net_write_u16(frame, ip + 10, header_checksum);
    let udp = ip + 20;
    net_write_u16(frame, udp, source_port);
    net_write_u16(frame, udp + 2, destination_port);
    net_write_u16(frame, udp + 4, udp_length as u16);
    net_write_u16(frame, udp + 6, 0);
    frame[udp + 8..udp + 8 + payload.len()].copy_from_slice(payload);
    Some(14 + total_length)
}

/// Returns (source IP, source port, UDP payload) for a frame addressed to
/// `destination_port`.
fn parse_udp(frame: &[u8], destination_port: u16) -> Option<([u8; 4], u16, &[u8])> {
    if frame.len() < 14 + 20 + 8 || frame[12..14] != [0x08, 0x00] {
        return None;
    }
    let header_length = ((frame[14] & 0xf) as usize) * 4;
    if header_length < 20 || frame[23] != 17 {
        return None;
    }
    let total_length = u16::from_be_bytes([frame[16], frame[17]]) as usize;
    if total_length < header_length + 8 || frame.len() < 14 + total_length {
        return None;
    }
    let udp = 14 + header_length;
    if u16::from_be_bytes([frame[udp + 2], frame[udp + 3]]) != destination_port {
        return None;
    }
    let source_port = u16::from_be_bytes([frame[udp], frame[udp + 1]]);
    let mut source_ip = [0u8; 4];
    source_ip.copy_from_slice(&frame[26..30]);
    Some((source_ip, source_port, &frame[udp + 8..14 + total_length]))
}

const DHCP_MAGIC: [u8; 4] = [0x63, 0x82, 0x53, 0x63];

#[derive(Clone, Copy, Default)]
struct DhcpReply {
    message_type: u8,
    address: [u8; 4],
    subnet: [u8; 4],
    router: [u8; 4],
    server: [u8; 4],
}

/// Builds a BOOTP/DHCP payload.
fn build_dhcp(
    buffer: &mut [u8],
    mac: [u8; 6],
    message_type: u8,
    requested: Option<[u8; 4]>,
    server: Option<[u8; 4]>,
) -> usize {
    for byte in buffer[..240].iter_mut() {
        *byte = 0;
    }
    buffer[0] = 1; // BOOTREQUEST
    buffer[1] = 1; // Ethernet
    buffer[2] = 6; // hardware address length
    buffer[4..8].copy_from_slice(&0x1234_5678u32.to_be_bytes()); // xid
    net_write_u16(buffer, 10, 0x8000); // broadcast
    buffer[28..34].copy_from_slice(&mac);
    buffer[236..240].copy_from_slice(&DHCP_MAGIC);
    let mut offset = 240;
    buffer[offset] = 53;
    buffer[offset + 1] = 1;
    buffer[offset + 2] = message_type;
    offset += 3;
    if let Some(ip) = requested {
        buffer[offset] = 50;
        buffer[offset + 1] = 4;
        buffer[offset + 2..offset + 6].copy_from_slice(&ip);
        offset += 6;
    }
    if let Some(ip) = server {
        buffer[offset] = 54;
        buffer[offset + 1] = 4;
        buffer[offset + 2..offset + 6].copy_from_slice(&ip);
        offset += 6;
    }
    buffer[offset] = 55; // parameter request list
    buffer[offset + 1] = 3;
    buffer[offset + 2] = 1; // subnet mask
    buffer[offset + 3] = 3; // router
    buffer[offset + 4] = 6; // DNS
    offset += 5;
    buffer[offset] = 255;
    offset += 1;
    // BOOTP/DHCP messages have a 300-byte minimum; slirp validates the size.
    while offset < 300 {
        buffer[offset] = 0;
        offset += 1;
    }
    offset
}

fn parse_dhcp(payload: &[u8]) -> Option<DhcpReply> {
    if payload.len() < 240 || payload[0] != 2 {
        return None;
    }
    if payload[236..240] != DHCP_MAGIC {
        return None;
    }
    let mut reply = DhcpReply::default();
    reply.address.copy_from_slice(&payload[16..20]); // yiaddr
    let mut offset = 240;
    while offset < payload.len() {
        let kind = payload[offset];
        if kind == 255 {
            break;
        }
        if kind == 0 {
            offset += 1;
            continue;
        }
        if offset + 2 > payload.len() {
            break;
        }
        let length = payload[offset + 1] as usize;
        if offset + 2 + length > payload.len() {
            break;
        }
        let value = &payload[offset + 2..offset + 2 + length];
        match kind {
            53 if length >= 1 => reply.message_type = value[0],
            1 if length >= 4 => reply.subnet.copy_from_slice(&value[..4]),
            3 if length >= 4 => reply.router.copy_from_slice(&value[..4]),
            54 if length >= 4 => reply.server.copy_from_slice(&value[..4]),
            _ => {}
        }
        offset += 2 + length;
    }
    Some(reply)
}

/// Performs DHCP DISCOVER/OFFER/REQUEST/ACK and returns the lease.
fn dhcp_exchange(net: &mut VirtioNet, frame: &mut [u8], tx: &mut [u8]) -> Option<DhcpReply> {
    let broadcast = [0xff; 6];
    let mut payload = [0u8; 300];

    let length = build_dhcp(&mut payload, net.mac, 1, None, None);
    let frame_length = build_udp(
        tx,
        net.mac,
        broadcast,
        [0, 0, 0, 0],
        [255, 255, 255, 255],
        68,
        67,
        &payload[..length],
    )?;
    if !net.transmit(&tx[..frame_length]) {
        return None;
    }
    let mut offer = None;
    for _ in 0..8 {
        if let Some(received) = net.receive(2_000_000, frame) {
            if let Some((_, _, body)) = parse_udp(&frame[..received], 68) {
                if let Some(reply) = parse_dhcp(body) {
                    if reply.message_type == 2 {
                        offer = Some(reply);
                        break;
                    }
                }
            }
        }
    }
    let offer = offer?;

    let length = build_dhcp(
        &mut payload,
        net.mac,
        3,
        Some(offer.address),
        Some(offer.server),
    );
    let frame_length = build_udp(
        tx,
        net.mac,
        broadcast,
        [0, 0, 0, 0],
        [255, 255, 255, 255],
        68,
        67,
        &payload[..length],
    )?;
    if !net.transmit(&tx[..frame_length]) {
        return None;
    }
    for _ in 0..8 {
        if let Some(received) = net.receive(2_000_000, frame) {
            if let Some((_, _, body)) = parse_udp(&frame[..received], 68) {
                if let Some(reply) = parse_dhcp(body) {
                    if reply.message_type == 5 {
                        return Some(reply);
                    }
                }
            }
        }
    }
    None
}

fn serial_print_ip(ip: [u8; 4]) {
    crate::serial_write_u64(ip[0] as u64);
    crate::serial_write(".");
    crate::serial_write_u64(ip[1] as u64);
    crate::serial_write(".");
    crate::serial_write_u64(ip[2] as u64);
    crate::serial_write(".");
    crate::serial_write_u64(ip[3] as u64);
}
const TCP_FIN: u8 = 0x01;
const TCP_SYN: u8 = 0x02;
const TCP_RST: u8 = 0x04;
const TCP_PSH: u8 = 0x08;
const TCP_ACK: u8 = 0x10;

fn checksum_accumulate(mut sum: u32, data: &[u8]) -> u32 {
    let mut index = 0usize;
    while index + 1 < data.len() {
        sum += u16::from_be_bytes([data[index], data[index + 1]]) as u32;
        index += 2;
    }
    if index < data.len() {
        sum += (data[index] as u32) << 8;
    }
    sum
}

fn checksum_finish(mut sum: u32) -> u16 {
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn tcp_checksum(source: [u8; 4], destination: [u8; 4], segment: &[u8]) -> u16 {
    let mut pseudo = [0u8; 12];
    pseudo[..4].copy_from_slice(&source);
    pseudo[4..8].copy_from_slice(&destination);
    pseudo[9] = 6; // TCP
    pseudo[10..12].copy_from_slice(&(segment.len() as u16).to_be_bytes());
    let sum = checksum_accumulate(checksum_accumulate(0, &pseudo), segment);
    checksum_finish(sum)
}

#[allow(clippy::too_many_arguments)]
fn build_tcp(
    frame: &mut [u8],
    mac: [u8; 6],
    destination_mac: [u8; 6],
    source: [u8; 4],
    destination: [u8; 4],
    source_port: u16,
    destination_port: u16,
    sequence: u32,
    acknowledgement: u32,
    flags: u8,
    payload: &[u8],
) -> Option<usize> {
    let tcp_length = 20 + payload.len();
    let total_length = 20 + tcp_length;
    if frame.len() < 14 + total_length {
        return None;
    }
    for byte in frame[..14 + total_length].iter_mut() {
        *byte = 0;
    }
    frame[0..6].copy_from_slice(&destination_mac);
    frame[6..12].copy_from_slice(&mac);
    net_write_u16(frame, 12, 0x0800);
    let ip = 14;
    frame[ip] = 0x45;
    net_write_u16(frame, ip + 2, total_length as u16);
    net_write_u16(frame, ip + 4, 0x0003);
    frame[ip + 8] = 64;
    frame[ip + 9] = 6; // TCP
    frame[ip + 12..ip + 16].copy_from_slice(&source);
    frame[ip + 16..ip + 20].copy_from_slice(&destination);
    let header_checksum = net_checksum(&frame[ip..ip + 20]);
    net_write_u16(frame, ip + 10, header_checksum);

    let tcp = ip + 20;
    net_write_u16(frame, tcp, source_port);
    net_write_u16(frame, tcp + 2, destination_port);
    net_write_u32(frame, tcp + 4, sequence);
    net_write_u32(frame, tcp + 8, acknowledgement);
    net_write_u16(frame, tcp + 12, (5u16 << 12) | flags as u16);
    net_write_u16(frame, tcp + 14, 4096); // window
    frame[tcp + 20..tcp + 20 + payload.len()].copy_from_slice(payload);
    let checksum = tcp_checksum(source, destination, &frame[tcp..tcp + tcp_length]);
    net_write_u16(frame, tcp + 16, checksum);
    Some(14 + total_length)
}

#[derive(Clone, Copy)]
struct TcpSegment {
    sequence: u32,
    acknowledgement: u32,
    flags: u8,
    payload_offset: usize,
    payload_length: usize,
}

fn parse_tcp(frame: &[u8], local_port: u16) -> Option<TcpSegment> {
    if frame.len() < 14 + 20 + 20 || frame[12..14] != [0x08, 0x00] {
        return None;
    }
    let header_length = ((frame[14] & 0xf) as usize) * 4;
    if header_length < 20 || frame[23] != 6 {
        return None;
    }
    let total_length = u16::from_be_bytes([frame[16], frame[17]]) as usize;
    if total_length < header_length + 20 || frame.len() < 14 + total_length {
        return None;
    }
    let tcp = 14 + header_length;
    if u16::from_be_bytes([frame[tcp + 2], frame[tcp + 3]]) != local_port {
        return None;
    }
    let data_offset = ((frame[tcp + 12] >> 4) as usize) * 4;
    if data_offset < 20 || header_length + data_offset > total_length {
        return None;
    }
    Some(TcpSegment {
        sequence: u32::from_be_bytes([
            frame[tcp + 4],
            frame[tcp + 5],
            frame[tcp + 6],
            frame[tcp + 7],
        ]),
        acknowledgement: u32::from_be_bytes([
            frame[tcp + 8],
            frame[tcp + 9],
            frame[tcp + 10],
            frame[tcp + 11],
        ]),
        flags: frame[tcp + 13],
        payload_offset: tcp + data_offset,
        payload_length: total_length - header_length - data_offset,
    })
}

/// Connects to `remote:remote_port`, sends a payload, and verifies the echo.
fn tcp_echo_test(
    net: &mut VirtioNet,
    mac: [u8; 6],
    gateway_mac: [u8; 6],
    local: [u8; 4],
    remote: [u8; 4],
    remote_port: u16,
    frame: &mut [u8],
    tx: &mut [u8],
) -> bool {
    let local_port = 40_000u16;
    let initial_sequence = 0x1000_0000u32;
    // 3 KB of deterministic payload: forces many TCP segments in both
    // directions instead of one frame.
    const PAYLOAD_SIZE: usize = 3000;
    let mut payload = [0u8; PAYLOAD_SIZE];
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte = (index & 0xff) as u8;
    }

    let Some(length) = build_tcp(
        tx,
        mac,
        gateway_mac,
        local,
        remote,
        local_port,
        remote_port,
        initial_sequence,
        0,
        TCP_SYN,
        &[],
    ) else {
        return false;
    };
    if !net.transmit(&tx[..length]) {
        return false;
    }

    let mut server_sequence = 0u32;
    let mut established = false;
    for _ in 0..8 {
        if let Some(received) = net.receive(2_000_000, frame) {
            if let Some(segment) = parse_tcp(&frame[..received], local_port) {
                if segment.flags & (TCP_SYN | TCP_ACK) == TCP_SYN | TCP_ACK
                    && segment.acknowledgement == initial_sequence.wrapping_add(1)
                {
                    server_sequence = segment.sequence;
                    established = true;
                    break;
                }
            }
        }
    }
    if !established {
        return false;
    }
    let mut acknowledgement = server_sequence.wrapping_add(1);
    let client_sequence = initial_sequence.wrapping_add(1);

    let Some(length) = build_tcp(
        tx,
        mac,
        gateway_mac,
        local,
        remote,
        local_port,
        remote_port,
        client_sequence,
        acknowledgement,
        TCP_ACK,
        &[],
    ) else {
        return false;
    };
    let _ = net.transmit(&tx[..length]);

    // Send the whole payload in MSS-sized segments.
    const CHUNK: usize = 1400;
    let mut sent = 0usize;
    while sent < payload.len() {
        let end = (sent + CHUNK).min(payload.len());
        let Some(length) = build_tcp(
            tx,
            mac,
            gateway_mac,
            local,
            remote,
            local_port,
            remote_port,
            client_sequence.wrapping_add(sent as u32),
            acknowledgement,
            TCP_PSH | TCP_ACK,
            &payload[sent..end],
        ) else {
            return false;
        };
        if !net.transmit(&tx[..length]) {
            return false;
        }
        sent = end;
    }

    // Reassemble the echoed stream in sequence order, acknowledging every
    // received segment.
    let mut echoed = 0usize;
    for _ in 0..64 {
        if echoed == payload.len() {
            break;
        }
        let Some(received) = net.receive(2_000_000, frame) else {
            break;
        };
        let Some(segment) = parse_tcp(&frame[..received], local_port) else {
            continue;
        };
        if segment.payload_length == 0 {
            if segment.flags & TCP_FIN != 0 {
                acknowledgement = segment.sequence.wrapping_add(1);
            }
            continue;
        }
        let start = segment.payload_offset;
        let end = start + segment.payload_length;
        let expected = server_sequence.wrapping_add(1).wrapping_add(echoed as u32);
        if segment.sequence != expected {
            continue; // out of order or duplicate: let it be retransmitted
        }
        if &frame[start..end] != &payload[echoed..echoed + segment.payload_length] {
            return false;
        }
        echoed += segment.payload_length;
        acknowledgement = segment.sequence.wrapping_add(segment.payload_length as u32);
        if let Some(length) = build_tcp(
            tx,
            mac,
            gateway_mac,
            local,
            remote,
            local_port,
            remote_port,
            client_sequence.wrapping_add(sent as u32),
            acknowledgement,
            TCP_ACK,
            &[],
        ) {
            let _ = net.transmit(&tx[..length]);
        }
    }
    let echoed = echoed == payload.len();

    // Close politely; the result only depends on the echoed payload.
    let next_sequence = client_sequence.wrapping_add(payload.len() as u32);
    if let Some(length) = build_tcp(
        tx,
        mac,
        gateway_mac,
        local,
        remote,
        local_port,
        remote_port,
        next_sequence,
        acknowledgement,
        TCP_FIN | TCP_ACK,
        &[],
    ) {
        let _ = net.transmit(&tx[..length]);
    }
    echoed
}
/// Brings up virtio-net, resolves the QEMU user-network gateway with ARP and
/// pings it, proving an end-to-end IPv4/ICMP RX path.
pub(crate) fn virtio_net_smoke() -> bool {
    let Some(mut net) = VirtioNet::init() else {
        return false;
    };
    let local = [10, 0, 2, 15];
    let gateway = [10, 0, 2, 2];
    let mut frame = [0u8; 2048];
    let mut tx = [0u8; 2048];

    let length = build_arp_request(&mut tx, net.mac, local, gateway);
    let mut gateway_mac = None;
    if net.transmit(&tx[..length]) {
        for _ in 0..4 {
            if let Some(received) = net.receive(2_000_000, &mut frame) {
                if let Some(mac) = parse_arp_reply(&frame[..received], gateway) {
                    gateway_mac = Some(mac);
                    break;
                }
            }
        }
    }

    let mut pings = 0u64;
    if let Some(mac) = gateway_mac {
        crate::serial_write("ginux: aarch64 virtio-net ARP OK\r\n");
        for sequence in 0..2u16 {
            let length = build_icmp_echo(&mut tx, net.mac, mac, local, gateway, sequence);
            if !net.transmit(&tx[..length]) {
                break;
            }
            let mut replied = false;
            for _ in 0..4 {
                if let Some(received) = net.receive(2_000_000, &mut frame) {
                    if parse_icmp_reply(&frame[..received], gateway, sequence) {
                        replied = true;
                        break;
                    }
                }
            }
            if !replied {
                break;
            }
            crate::serial_write("ginux: aarch64 virtio-net icmp seq=");
            crate::serial_write_u64(sequence as u64);
            crate::serial_write(" OK\r\n");
            pings += 1;
        }
    }
    let mut dhcp_ok = false;
    let mut lease = DhcpReply::default();
    if pings >= 2 {
        if let Some(acknowledgement) = dhcp_exchange(&mut net, &mut frame, &mut tx) {
            lease = acknowledgement;
            dhcp_ok = true;
        }
    }
    let mut tcp_ok = false;
    if dhcp_ok {
        if let Some(mac) = gateway_mac {
            let device_mac = net.mac;
            tcp_ok = tcp_echo_test(
                &mut net,
                device_mac,
                mac,
                lease.address,
                gateway,
                12_345,
                &mut frame,
                &mut tx,
            );
        }
    }
    net.reset();
    crate::serial_write("ginux: aarch64 virtio-net rx used=");
    crate::serial_write_u64(unsafe { core::ptr::read_volatile(&NET_RX_USED.idx) } as u64);
    crate::serial_write(" pings=");
    crate::serial_write_u64(pings);
    crate::serial_write("\r\n");
    if pings >= 2 {
        crate::serial_write("ginux: aarch64 virtio-net ICMP OK\r\n");
    } else {
        crate::serial_write("ginux: aarch64 virtio-net ICMP FAIL\r\n");
    }
    if dhcp_ok {
        crate::serial_write("ginux: aarch64 virtio-net DHCP ip=");
        serial_print_ip(lease.address);
        crate::serial_write(" mask=");
        serial_print_ip(lease.subnet);
        crate::serial_write(" gw=");
        serial_print_ip(lease.router);
        crate::serial_write("\r\n");
        crate::serial_write("ginux: aarch64 virtio-net DHCP OK\r\n");
    } else {
        crate::serial_write("ginux: aarch64 virtio-net DHCP FAIL\r\n");
    }
    if tcp_ok {
        crate::serial_write("ginux: aarch64 virtio-net TCP OK\r\n");
    } else {
        crate::serial_write("ginux: aarch64 virtio-net TCP FAIL\r\n");
    }
    pings >= 2 && dhcp_ok && tcp_ok
}
