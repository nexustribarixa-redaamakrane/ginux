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
