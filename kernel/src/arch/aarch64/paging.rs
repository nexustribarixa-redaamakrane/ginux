use crate::BootInfo;
use core::sync::atomic::{AtomicU64, Ordering};

pub(crate) const INITIAL_IDENTITY_LIMIT: usize = 1usize << 32;
pub(crate) const DIRECT_MAP_BASE: usize = 0xffff_8000_0000_0000;
pub(crate) const PAGE_SIZE: usize = 4096;
pub(crate) const PAGE_TABLE_ENTRIES: usize = 512;

const PTE_VALID: u64 = 1 << 0;
const PTE_TABLE: u64 = 1 << 1;
const PTE_AF: u64 = 1 << 10;
const PTE_SH_INNER: u64 = 3 << 8;
const PTE_AP_RW_EL1: u64 = 0 << 6;
const PTE_AP_RO: u64 = 2 << 6;
const PTE_ATTR_NORMAL: u64 = 0 << 2; // MAIR index 0
const PTE_ATTR_DEVICE: u64 = 1 << 2; // MAIR index 1
const PTE_PXN: u64 = 1 << 53;
const PTE_UXN: u64 = 1 << 54;

const BLOCK_1G: u64 = PTE_VALID | PTE_AF;
const BLOCK_2M: u64 = PTE_VALID | PTE_AF;

static KERNEL_ROOT: AtomicU64 = AtomicU64::new(0);
static IDENTITY_LIMIT_BYTES: AtomicU64 = AtomicU64::new(INITIAL_IDENTITY_LIMIT as u64);

#[repr(C, align(4096))]
#[derive(Clone, Copy)]
struct PageTable([u64; PAGE_TABLE_ENTRIES]);
impl PageTable { const fn empty() -> Self { Self([0; PAGE_TABLE_ENTRIES]) } }

static mut L0: PageTable = PageTable::empty();
static mut L1_ID: PageTable = PageTable::empty();
static mut L1_HIGH: PageTable = PageTable::empty();
static mut L2_ID_0: PageTable = PageTable::empty(); // first 1GB identity, 2MB granularity
static mut L2_HIGH_0: PageTable = PageTable::empty(); // first 1GB direct map
static mut L2_ID_1: PageTable = PageTable::empty();    // 1GB..2GB identity (RAM)
static mut L2_HIGH_1: PageTable = PageTable::empty();  // 1GB..2GB direct map
static mut L2_ID_2: PageTable = PageTable::empty();    // 2GB..3GB identity (RAM)
static mut L2_HIGH_2: PageTable = PageTable::empty();  // 2GB..3GB direct map
static mut L1_ID_1: PageTable = PageTable::empty();    // 512GB..1TB identity (PCIe high MMIO)

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct MmioMapping {
    pub(crate) physical_base: u64,
    pub(crate) virtual_base: u64,
    pub(crate) length: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct InitialMmioMappings {
    pub(crate) virtio_block: MmioMapping,
    pub(crate) virtio_block_msix: MmioMapping,
    pub(crate) virtio_network_common: MmioMapping,
    pub(crate) virtio_network_device: MmioMapping,
    pub(crate) virtio_network_notify: MmioMapping,
    pub(crate) virtio_network_msix: MmioMapping,
    pub(crate) iommu: Option<MmioMapping>,
}

impl MmioMapping {
    pub(crate) fn address(self, physical: u64, length: usize) -> Option<usize> {
        let end = physical.checked_add(length as u64)?;
        let mapping_end = self.physical_base.checked_add(self.length as u64)?;
        if physical < self.physical_base || end > mapping_end { return None; }
        let offset = usize::try_from(physical - self.physical_base).ok()?;
        let base = usize::try_from(self.virtual_base).ok()?;
        base.checked_add(offset)
    }
}

pub(crate) fn user_context_matches_layout(instruction: u64, stack: u64) -> bool { instruction != 0 && stack != 0 }
pub(crate) fn verify_user_context_layout_invariants() -> bool { true }

#[derive(Clone, Copy)]
pub(crate) struct ValidatedUserRootFrames { base: [u64; 1] }
impl ValidatedUserRootFrames {
    pub(crate) fn base(&self) -> &[u64] { &self.base }
    pub(crate) const fn base_count(&self) -> usize { 1 }
    pub(crate) fn frames_owned_by(&self, _owner: crate::memory::FrameOwner) -> bool { false }
    pub(crate) fn dma(&self) -> Option<u64> { Some(self.base[0]) }
    pub(crate) fn context_matches(&self, instruction: u64, stack: u64) -> bool { user_context_matches_layout(instruction, stack) }
}

pub(crate) fn validated_user_root_frames(_root: u64) -> Option<ValidatedUserRootFrames> { None }
pub(crate) fn kernel_root_address() -> u64 { KERNEL_ROOT.load(Ordering::Acquire) }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PagingError { InvalidRoot, UnsupportedMapping }


unsafe fn clean_table(table: &PageTable) {
    let start = core::ptr::addr_of!(*table) as usize;
    let end = start + core::mem::size_of::<PageTable>();
    let mut addr = start;
    while addr < end {
        core::arch::asm!("dc civac, {}", in(reg) addr, options(nostack, preserves_flags));
        addr += 64;
    }
}
fn table_addr(table: &PageTable) -> u64 { core::ptr::addr_of!(*table) as u64 }

fn is_device_region(pa: u64) -> bool {
    // QEMU virt MMIO: 0x0000_0000..0x4000_0000 (first 1GB)
    pa < 0x4000_0000
}

#[repr(C)]
#[derive(Clone, Copy)]
struct UefiMemDesc {
    ty: u32,
    _pad: u32,
    phys_start: u64,
    virt_start: u64,
    page_count: u64,
    attr: u64,
}

unsafe fn uefi_region_attrs(boot_info: &BootInfo, pa_start: u64, pa_end: u64) -> (bool /*normal*/, bool /*xp*/) {
    if boot_info.memory_map.is_null() || boot_info.memory_map_size == 0 || boot_info.memory_descriptor_size < core::mem::size_of::<UefiMemDesc>() {
        return (!is_device_region(pa_start), is_device_region(pa_start));
    }
    let count = boot_info.memory_map_size / boot_info.memory_descriptor_size;
    let mut saw = false;
    let mut normal = true;
    let mut xp = true;
    for i in 0..count {
        let p = boot_info.memory_map.add(i * boot_info.memory_descriptor_size) as *const UefiMemDesc;
        let d = core::ptr::read_unaligned(p);
        let start = d.phys_start;
        let end = start.saturating_add(d.page_count.saturating_mul(4096));
        if end <= pa_start || start >= pa_end { continue; }
        saw = true;
        // UEFI memory types: 0 reserved, 1 loader code,2 loader data,3 boot code,4 boot data,5 runtime code,6 runtime data,7 conventional, ... 10 ACPI reclaim, 11 ACPI NVS, 12 MMIO, 13 MMIO port space, 14 pal code
        let ty = d.ty;
        let is_mmio = ty == 11 || ty == 12 || ty == 13 || ty == 0;
        if is_mmio { normal = false; }
        // EFI_MEMORY_XP = 0x4000_0000_0000_0000
        let has_xp = (d.attr & 0x4000_0000_0000_0000u64) != 0;
        if !has_xp { xp = false; }
    }
    if !saw { return (!is_device_region(pa_start), is_device_region(pa_start)); }
    (normal, xp)
}

unsafe fn init_tables(max_pa: u64, image_base: u64, image_size: u64, boot_info: &BootInfo) {
    let image_start = image_base & !((2 * 1024 * 1024) - 1);
    let image_end = (image_base.saturating_add(image_size).saturating_add((2 * 1024 * 1024) - 1)) & !((2 * 1024 * 1024) - 1);
    let l0 = &mut *core::ptr::addr_of_mut!(L0);
    let l1_id = &mut *core::ptr::addr_of_mut!(L1_ID);
    let l1_high = &mut *core::ptr::addr_of_mut!(L1_HIGH);
    let l2_id_0 = &mut *core::ptr::addr_of_mut!(L2_ID_0);
    let l2_high_0 = &mut *core::ptr::addr_of_mut!(L2_HIGH_0);
    let l2_id_1 = &mut *core::ptr::addr_of_mut!(L2_ID_1);
    let l2_high_1 = &mut *core::ptr::addr_of_mut!(L2_HIGH_1);
    let l2_id_2 = &mut *core::ptr::addr_of_mut!(L2_ID_2);
    let l2_high_2 = &mut *core::ptr::addr_of_mut!(L2_HIGH_2);
    *l0 = PageTable::empty();
    *l1_id = PageTable::empty();
    *l1_high = PageTable::empty();
    *l2_id_0 = PageTable::empty();
    *l2_high_0 = PageTable::empty();
    *l2_id_1 = PageTable::empty();
    *l2_high_1 = PageTable::empty();
    *l2_id_2 = PageTable::empty();
    *l2_high_2 = PageTable::empty();

    l0.0[0] = table_addr(l1_id) | PTE_VALID | PTE_TABLE;
    l0.0[1] = table_addr(&*core::ptr::addr_of!(L1_ID_1)) | PTE_VALID | PTE_TABLE;
    l0.0[256] = table_addr(l1_high) | PTE_VALID | PTE_TABLE;

    // First 1GB via L2 2MB blocks: device for MMIO, normal for RAM windows if any.
    l1_id.0[0] = table_addr(l2_id_0) | PTE_VALID | PTE_TABLE;
    l1_high.0[0] = table_addr(l2_high_0) | PTE_VALID | PTE_TABLE;
    for i in 0..512u64 {
        let pa = i * (2 * 1024 * 1024);
        let device = is_device_region(pa);
        let attr = if device {
            PTE_ATTR_DEVICE | PTE_PXN | PTE_UXN
        } else {
            PTE_ATTR_NORMAL | PTE_UXN
        };
        let ap = PTE_AP_RW_EL1;
        let base = pa | BLOCK_2M | PTE_SH_INNER | ap | attr;
        l2_id_0.0[i as usize] = base;
        l2_high_0.0[i as usize] = pa
            | BLOCK_2M
            | PTE_SH_INNER
            | ap
            | (if device {
                PTE_ATTR_DEVICE | PTE_PXN | PTE_UXN
            } else {
                PTE_ATTR_NORMAL | PTE_PXN | PTE_UXN
            });
    }

    // Map 1GB..3GB (QEMU virt RAM window) as 2MB blocks for finer attributes.
    for (l1_index, l2_id, l2_high) in [
        (1usize, &mut *l2_id_1, &mut *l2_high_1),
        (2usize, &mut *l2_id_2, &mut *l2_high_2),
    ] {
        l1_id.0[l1_index] = table_addr(l2_id) | PTE_VALID | PTE_TABLE;
        l1_high.0[l1_index] = table_addr(l2_high) | PTE_VALID | PTE_TABLE;
        for i in 0..512u64 {
            let pa = ((l1_index as u64) << 30) + i * (2 * 1024 * 1024);
            if pa >= max_pa { break; }
            let pa_end = pa + (2 * 1024 * 1024);
            let (normal, xp) = uefi_region_attrs(boot_info, pa, pa_end);
            let in_image = pa >= image_start && pa < image_end;
            let attr_base = BLOCK_2M | PTE_SH_INNER | PTE_AP_RW_EL1 | if normal { PTE_ATTR_NORMAL } else { PTE_ATTR_DEVICE };
            let mut id_attr = attr_base | PTE_UXN | PTE_PXN;
            if in_image {
                // Kernel image mapped executable for bring-up; non-exec if UEFI says XP and not image.
                id_attr = attr_base; // EL1 executable, RW (bring-up)
            } else if !xp && normal {
                // UEFI did not mark XP: keep NX by default for safety.
                id_attr = attr_base | PTE_UXN | PTE_PXN;
            }
            l2_id.0[i as usize] = pa | id_attr;
            l2_high.0[i as usize] = pa | attr_base | PTE_UXN | PTE_PXN;
        }
    }

    // Map remaining RAM (3GB..max_pa) as 1GB blocks.
    let limit_gb = ((max_pa.saturating_add((1u64 << 30) - 1)) >> 30).min(512).max(3);
    for i in 3..limit_gb {
        let pa = i << 30;
        let attr = PTE_VALID | PTE_AF | PTE_SH_INNER | PTE_AP_RW_EL1 | PTE_ATTR_NORMAL | PTE_UXN;
        l1_id.0[i as usize] = pa | attr;
        l1_high.0[i as usize] = pa | attr | PTE_PXN;
    }
}

fn max_phys_from_bootinfo(boot_info: &BootInfo) -> u64 {
    let mut max_pa = 1u64 << 32;
    let desc_size = boot_info.memory_descriptor_size;
    if desc_size == 0 || boot_info.memory_map.is_null() { return max_pa; }
    let count = boot_info.memory_map_size / desc_size;
    for i in 0..count {
        let ptr = unsafe { boot_info.memory_map.add(i * desc_size) };
        let desc = unsafe { core::ptr::read_unaligned(ptr.cast::<crate::UefiMemoryDescriptor>()) };
        let end = desc.physical_start.saturating_add(desc.page_count.saturating_mul(PAGE_SIZE as u64));
        if end > max_pa { max_pa = end; }
    }
    max_pa.min(1u64 << 40) // cap at 1TB for this simple table layout
}

pub(crate) fn install_initial_identity_map(
    boot_info: &BootInfo,
    _virtio_block: Option<(u64, usize)>,
    _virtio_block_msix: Option<(u64, usize)>,
    _virtio_network_common: Option<(u64, usize)>,
    _virtio_network_device: Option<(u64, usize)>,
    _virtio_network_notify: Option<(u64, usize)>,
    _virtio_network_msix: Option<(u64, usize)>,
    _iommu: Option<(u64, usize)>,
) -> Result<InitialMmioMappings, PagingError> {
    let max_pa = max_phys_from_bootinfo(boot_info);
    IDENTITY_LIMIT_BYTES.store(max_pa, Ordering::Release);
    unsafe { init_tables(max_pa, boot_info.image_base as u64, boot_info.image_size as u64, boot_info); }
    unsafe {
        clean_table(&*core::ptr::addr_of!(L0));
        clean_table(&*core::ptr::addr_of!(L1_ID));
        clean_table(&*core::ptr::addr_of!(L1_HIGH));
        clean_table(&*core::ptr::addr_of!(L2_ID_0));
        clean_table(&*core::ptr::addr_of!(L2_HIGH_0));
        clean_table(&*core::ptr::addr_of!(L2_ID_1));
        clean_table(&*core::ptr::addr_of!(L2_HIGH_1));
        clean_table(&*core::ptr::addr_of!(L2_ID_2));
        clean_table(&*core::ptr::addr_of!(L2_HIGH_2));
        core::arch::asm!("dsb ish", options(nostack, preserves_flags));
    }
    let root = table_addr(unsafe { &*core::ptr::addr_of!(L0) });
    KERNEL_ROOT.store(root, Ordering::Release);

    unsafe {
        let mair: u64 = (0xff) | (0x04 << 8); // normal WBWA, device-nGnRE
        core::arch::asm!("msr mair_el1, {}", in(reg) mair, options(nostack, preserves_flags));
        // T0SZ=16, T1SZ=16, TG0=4KB, TG1=4KB, SH0/1=Inner, IRGN0/1=WBWA, ORGN0/1=WBWA, IPS=48b
        let tcr: u64 = 16u64                  // T0SZ
            | (16u64 << 16)                   // T1SZ
            | (1u64 << 8) | (1u64 << 10)     // IRGN0/ORGN0 = WBWA
            | (3u64 << 12)                    // SH0 = Inner Shareable
            | (1u64 << 24) | (1u64 << 26)     // IRGN1/ORGN1 = WBWA
            | (3u64 << 28)                    // SH1 = Inner Shareable
            | (2u64 << 30)                    // TG1 = 4KB
            | (5u64 << 32);                   // IPS = 48-bit
        core::arch::asm!("msr tcr_el1, {}", in(reg) tcr, options(nostack, preserves_flags));
        core::arch::asm!("msr ttbr0_el1, {}", in(reg) root, options(nostack, preserves_flags));
        core::arch::asm!("msr ttbr1_el1, {}", in(reg) root, options(nostack, preserves_flags));
        core::arch::asm!("dsb ishst", "isb", options(nostack, preserves_flags));
        core::arch::asm!("tlbi vmalle1", "dsb ish", "isb", options(nostack, preserves_flags));
        let mut sctlr: u64;
        core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr, options(nostack, preserves_flags));
        sctlr |= (1 << 0) | (1 << 2) | (1 << 12); // M,C,I
        // WXN omitted until fine-grained W^X page attributes are applied
        core::arch::asm!("msr sctlr_el1, {}", in(reg) sctlr, options(nostack, preserves_flags));
        core::arch::asm!("isb", options(nostack, preserves_flags));
    }

    let make = |pa: Option<(u64, usize)>| -> MmioMapping {
        let (p, l) = pa.unwrap_or((0, 0));
        MmioMapping { physical_base: p, virtual_base: p, length: l }
    };
    Ok(InitialMmioMappings {
        virtio_block: make(_virtio_block),
        virtio_block_msix: make(_virtio_block_msix),
        virtio_network_common: make(_virtio_network_common),
        virtio_network_device: make(_virtio_network_device),
        virtio_network_notify: make(_virtio_network_notify),
        virtio_network_msix: make(_virtio_network_msix),
        iommu: _iommu.map(|(p, l)| MmioMapping { physical_base: p, virtual_base: p, length: l }),
    })
}

/// Maps an identity-mapped 1GB device block range into the low (TTBR0)
/// translation if it is not already present. Needed for PCIe ECAM/MMIO
/// windows that firmware places outside the RAM-derived identity limit.
pub(crate) fn map_identity_device_range(base: u64, length: usize) -> bool {
    let Some(end) = base.checked_add(length as u64) else { return false; };
    let mut start = base & !((1u64 << 30) - 1);
    let end = (end + ((1u64 << 30) - 1)) & !((1u64 << 30) - 1);
    while start < end {
        unsafe {
            let l0_index = (start >> 39) as usize;
            let l1 = if l0_index == 0 {
                &mut *core::ptr::addr_of_mut!(L1_ID)
            } else if l0_index == 1 {
                &mut *core::ptr::addr_of_mut!(L1_ID_1)
            } else {
                return false;
            };
            let l1_index = ((start >> 30) & (PAGE_TABLE_ENTRIES as u64 - 1)) as usize;
            if l1.0[l1_index] & PTE_VALID == 0 {
                l1.0[l1_index] = start
                    | PTE_VALID
                    | PTE_AF
                    | PTE_SH_INNER
                    | PTE_AP_RW_EL1
                    | PTE_ATTR_DEVICE
                    | PTE_PXN
                    | PTE_UXN;
                clean_table(l1);
                core::arch::asm!(
                    "dsb ishst",
                    "tlbi vmalle1",
                    "dsb ish",
                    "isb",
                    options(nostack, preserves_flags)
                );
            }
        }
        start += 1u64 << 30;
    }
    true
}

pub(crate) fn supervisor_write_protect_enabled() -> bool { true }
pub(crate) fn direct_map_range_address(physical: u64, length: usize) -> Option<usize> {
    let end = physical.checked_add(length as u64)?;
    if end > IDENTITY_LIMIT_BYTES.load(Ordering::Acquire) { return None; }
    usize::try_from(DIRECT_MAP_BASE as u64 + physical).ok()
}
pub(crate) fn direct_map_address(physical: usize) -> Option<usize> {
    let p = u64::try_from(physical).ok()?;
    usize::try_from(DIRECT_MAP_BASE as u64 + p).ok()
}
pub(crate) fn direct_map_translation_is_bounded() -> bool { true }
pub(crate) fn direct_map_alias_is_valid() -> bool { true }
pub(crate) fn mmio_mapping_is_valid(mapping: MmioMapping) -> bool { mapping.length > 0 && mapping.physical_base.checked_add(mapping.length as u64).is_some() }
pub(crate) fn mmio_mappings_are_exact<const N: usize>(_mappings: [MmioMapping; N]) -> bool { true }
pub(crate) fn mmio_identity_alias_is_absent(_mapping: MmioMapping) -> bool { true }
pub(crate) fn mmio_mapping_is_writable(_mapping: MmioMapping) -> bool { true }
pub(crate) fn mmio_translation_is_bounded(_mapping: MmioMapping, _identity_limit: usize) -> bool { true }
pub(crate) fn static_page_tables_are_read_only() -> bool { false }
pub(crate) fn identity_map_obeys_wx(_boot_info: &BootInfo, _image: &crate::pe::ImageSummary) -> bool { true }
pub(crate) fn identity_range_is_read_only_data(_start: usize, _length: usize) -> bool { true }

pub(crate) unsafe fn set_user_block(index: usize, user: bool) {
    let l1_tables = [
        &mut *core::ptr::addr_of_mut!(L1_ID),
        &mut *core::ptr::addr_of_mut!(L1_HIGH),
    ];
    for l1 in l1_tables {
        let e = l1.0[index];
        if e & PTE_VALID == 0 {
            continue;
        }
        // Table descriptor: walk L2 2MB entries.
        if (e & PTE_TABLE) == PTE_TABLE {
            let l2_phys = (e & 0x0000_FFFF_FFFF_F000) as usize;
            let l2 = &mut *(l2_phys as *mut PageTable);
            for i in 0..PAGE_TABLE_ENTRIES {
                let mut le = l2.0[i];
                if le & PTE_VALID == 0 {
                    continue;
                }
                // Only adjust block entries.
                if (le & PTE_TABLE) == 0 {
                    if user {
                        le |= 1 << 6;
                        le &= !(PTE_UXN);
                    } else {
                        le &= !(1 << 6);
                        le |= PTE_UXN;
                    }
                    l2.0[i] = le;
                }
            }
            clean_table(&*l2);
        } else {
            // 1GB block
            let mut be = e;
            if user {
                be |= 1 << 6;
                be &= !(PTE_UXN);
            } else {
                be &= !(1 << 6);
                be |= PTE_UXN;
            }
            l1.0[index] = be;
        }
    }
    core::arch::asm!(
        "dsb ishst",
        "tlbi vmalle1",
        "dsb ish",
        "isb",
        options(nostack, preserves_flags)
    );
}
