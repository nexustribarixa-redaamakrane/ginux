pub(crate) mod acpi;
pub(crate) mod fat;
pub(crate) mod apic;
pub(crate) mod cpu;
pub(crate) mod iommu;
pub(crate) mod paging;
pub(crate) mod pci;
pub(crate) mod pcie;
pub(crate) mod smp;
pub(crate) mod timer;

// AArch64-specific modules
pub(crate) mod gic;
pub(crate) mod psci;
pub(crate) mod uart;
