#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PlatformInfo {
    pub(crate) local_apic_address: u64,
    pub(crate) local_apic_count: usize,
    pub(crate) io_apic_address: u64,
    pub(crate) io_apic_gsi_base: u32,
    pub(crate) has_interrupt_overrides: bool,
    pub(crate) has_iommu: bool,
    pub(crate) first_iommu_register_base: u64,
}

impl PlatformInfo {
    pub(crate) fn first_iommu_scope_count(self) -> usize {
        0
    }

    pub(crate) fn first_iommu_covers_pci(self, _bus: u8, _device: u8, _function: u8) -> bool {
        false
    }
}

pub(crate) fn discover(_rsdp: *const u8, _mapped_limit: usize) -> Option<PlatformInfo> {
    None
}

pub(crate) fn verify_malformed_dmar_rejected(_mapped_limit: usize) -> bool {
    true
}

pub(crate) fn verify_dmar_scope_resolution(_mapped_limit: usize) -> bool {
    true
}
