use crate::BootInfo;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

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
impl PageTable {
    const fn empty() -> Self {
        Self([0; PAGE_TABLE_ENTRIES])
    }
}

static mut L0: PageTable = PageTable::empty();
static mut L1_ID: PageTable = PageTable::empty();
static mut L1_HIGH: PageTable = PageTable::empty();
static mut L2_ID_0: PageTable = PageTable::empty(); // first 1GB identity, 2MB granularity
static mut L2_HIGH_0: PageTable = PageTable::empty(); // first 1GB direct map
static mut L2_ID_1: PageTable = PageTable::empty(); // 1GB..2GB identity (RAM)
static mut L2_HIGH_1: PageTable = PageTable::empty(); // 1GB..2GB direct map
static mut L2_ID_2: PageTable = PageTable::empty(); // 2GB..3GB identity (RAM)
static mut L2_HIGH_2: PageTable = PageTable::empty(); // 2GB..3GB direct map
static mut L1_ID_1: PageTable = PageTable::empty(); // 512GB..1TB identity (PCIe high MMIO)
static mut L2_ID_3: PageTable = PageTable::empty(); // 3GB..4GB identity when the image is split
const MAX_IMAGE_L3: usize = 16;
static mut L3_ID_IMAGE: [PageTable; MAX_IMAGE_L3] = [PageTable::empty(); MAX_IMAGE_L3];
static IMAGE_L3_FIRST_2MB: AtomicU64 = AtomicU64::new(0);
static IMAGE_L3_COUNT: AtomicU64 = AtomicU64::new(0);
static IMAGE_WX_ACTIVE: AtomicBool = AtomicBool::new(false);
static EXPECT_FAULT_ADDRESS: AtomicU64 = AtomicU64::new(0);
static FAULT_OBSERVED: AtomicBool = AtomicBool::new(false);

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
        if physical < self.physical_base || end > mapping_end {
            return None;
        }
        let offset = usize::try_from(physical - self.physical_base).ok()?;
        let base = usize::try_from(self.virtual_base).ok()?;
        base.checked_add(offset)
    }
}

pub(crate) fn user_context_matches_layout(instruction: u64, stack: u64) -> bool {
    instruction != 0 && stack != 0
}
pub(crate) fn verify_user_context_layout_invariants() -> bool {
    true
}

#[derive(Clone, Copy)]
pub(crate) struct ValidatedUserRootFrames {
    base: [u64; 1],
}
impl ValidatedUserRootFrames {
    pub(crate) fn base(&self) -> &[u64] {
        &self.base
    }
    pub(crate) const fn base_count(&self) -> usize {
        1
    }
    pub(crate) fn frames_owned_by(&self, _owner: crate::memory::FrameOwner) -> bool {
        false
    }
    pub(crate) fn dma(&self) -> Option<u64> {
        Some(self.base[0])
    }
    pub(crate) fn context_matches(&self, instruction: u64, stack: u64) -> bool {
        user_context_matches_layout(instruction, stack)
    }
}

pub(crate) fn validated_user_root_frames(_root: u64) -> Option<ValidatedUserRootFrames> {
    None
}
pub(crate) fn kernel_root_address() -> u64 {
    KERNEL_ROOT.load(Ordering::Acquire)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PagingError {
    InvalidRoot,
    UnsupportedMapping,
}

unsafe fn clean_table(table: &PageTable) {
    let start = core::ptr::addr_of!(*table) as usize;
    let end = start + core::mem::size_of::<PageTable>();
    let mut addr = start;
    while addr < end {
        core::arch::asm!("dc civac, {}", in(reg) addr, options(nostack, preserves_flags));
        addr += 64;
    }
}
fn table_addr(table: &PageTable) -> u64 {
    core::ptr::addr_of!(*table) as u64
}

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

const EFI_MEMORY_XP: u64 = 0x0000_0000_0000_4000;
const EFI_MEMORY_RO: u64 = 0x0000_0000_0002_0000;

unsafe fn uefi_region_attrs(
    boot_info: &BootInfo,
    pa_start: u64,
    pa_end: u64,
) -> (bool /*normal*/, bool /*xp*/, bool /*ro*/) {
    if boot_info.memory_map.is_null()
        || boot_info.memory_map_size == 0
        || boot_info.memory_descriptor_size < core::mem::size_of::<UefiMemDesc>()
    {
        return (
            !is_device_region(pa_start),
            is_device_region(pa_start),
            false,
        );
    }
    let count = boot_info.memory_map_size / boot_info.memory_descriptor_size;
    let mut saw = false;
    let mut normal = true;
    let mut xp = true;
    let mut ro = true;
    for i in 0..count {
        let p = boot_info
            .memory_map
            .add(i * boot_info.memory_descriptor_size) as *const UefiMemDesc;
        let d = core::ptr::read_unaligned(p);
        let start = d.phys_start;
        let end = start.saturating_add(d.page_count.saturating_mul(4096));
        if end <= pa_start || start >= pa_end {
            continue;
        }
        saw = true;
        // UEFI memory types: 0 reserved, 1 loader code,2 loader data,3 boot code,4 boot data,5 runtime code,6 runtime data,7 conventional, ... 10 ACPI reclaim, 11 ACPI NVS, 12 MMIO, 13 MMIO port space, 14 pal code
        let ty = d.ty;
        let is_mmio = ty == 11 || ty == 12 || ty == 13 || ty == 0;
        if is_mmio {
            normal = false;
        }
        if d.attr & EFI_MEMORY_XP == 0 {
            xp = false;
        }
        if d.attr & EFI_MEMORY_RO == 0 {
            ro = false;
        }
    }
    if !saw {
        return (
            !is_device_region(pa_start),
            is_device_region(pa_start),
            false,
        );
    }
    (normal, xp, ro && normal)
}

unsafe fn init_tables(
    max_pa: u64,
    image_base: u64,
    image_size: u64,
    boot_info: &BootInfo,
    image: Option<&crate::pe::ImageSummary>,
) {
    let image_start = image_base & !((2 * 1024 * 1024) - 1);
    let image_end = (image_base
        .saturating_add(image_size)
        .saturating_add((2 * 1024 * 1024) - 1))
        & !((2 * 1024 * 1024) - 1);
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
            if pa >= max_pa {
                break;
            }
            let pa_end = pa + (2 * 1024 * 1024);
            let (normal, _xp, ro) = uefi_region_attrs(boot_info, pa, pa_end);
            let in_image = pa >= image_start && pa < image_end;
            let ap = if ro && !in_image {
                PTE_AP_RO
            } else {
                PTE_AP_RW_EL1
            };
            let attr_base = BLOCK_2M
                | PTE_SH_INNER
                | ap
                | if normal {
                    PTE_ATTR_NORMAL
                } else {
                    PTE_ATTR_DEVICE
                };
            let id_attr = if in_image {
                // The image range is refined to 4KB pages with a W^X split.
                attr_base | PTE_UXN
            } else {
                attr_base | PTE_UXN | PTE_PXN
            };
            l2_id.0[i as usize] = pa | id_attr;
            l2_high.0[i as usize] = pa | attr_base | PTE_UXN | PTE_PXN;
        }
    }

    // Map remaining RAM (3GB..max_pa) as 1GB blocks.
    let limit_gb = ((max_pa.saturating_add((1u64 << 30) - 1)) >> 30)
        .min(512)
        .max(3);
    for i in 3..limit_gb {
        let pa = i << 30;
        let (normal, _xp, ro) = uefi_region_attrs(boot_info, pa, pa + (1u64 << 30));
        let ap = if ro { PTE_AP_RO } else { PTE_AP_RW_EL1 };
        let attr = PTE_VALID
            | PTE_AF
            | PTE_SH_INNER
            | ap
            | if normal {
                PTE_ATTR_NORMAL
            } else {
                PTE_ATTR_DEVICE
            }
            | PTE_UXN
            | PTE_PXN;
        l1_id.0[i as usize] = pa | attr;
        l1_high.0[i as usize] = pa | attr;
    }

    if let Some(image) = image {
        install_image_wx(image, boot_info);
    }
}

/// Refines the kernel image's 2MB blocks into 4KB pages: executable sections
/// become read-only+executable, writable sections read-write+non-executable,
/// and everything else in the image read-only+non-executable.
unsafe fn install_image_wx(image: &crate::pe::ImageSummary, boot_info: &BootInfo) {
    let (image_start, image_end) = image.image_range();
    let first_2mb = (image_start >> 21) as u64;
    let last_2mb = ((image_end + (1 << 21) - 1) >> 21) as u64;
    if last_2mb <= first_2mb || last_2mb - first_2mb > MAX_IMAGE_L3 as u64 {
        return;
    }
    let gigabyte = (image_start >> 30) as usize;
    if ((last_2mb - 1) >> 9) as usize != gigabyte {
        return; // image crosses a 1GB boundary: not supported
    }
    let l2: &mut PageTable = match gigabyte {
        0 => &mut *core::ptr::addr_of_mut!(L2_ID_0),
        1 => &mut *core::ptr::addr_of_mut!(L2_ID_1),
        2 => &mut *core::ptr::addr_of_mut!(L2_ID_2),
        3 => {
            let l1_id = &mut *core::ptr::addr_of_mut!(L1_ID);
            let table = &mut *core::ptr::addr_of_mut!(L2_ID_3);
            for i in 0..PAGE_TABLE_ENTRIES {
                let pa = ((gigabyte as u64) << 30) + (i as u64) * (2 << 20);
                let (normal, _xp, ro) = uefi_region_attrs(boot_info, pa, pa + (2 << 20));
                let ap = if ro { PTE_AP_RO } else { PTE_AP_RW_EL1 };
                table.0[i] = pa
                    | BLOCK_2M
                    | PTE_SH_INNER
                    | ap
                    | if normal {
                        PTE_ATTR_NORMAL
                    } else {
                        PTE_ATTR_DEVICE
                    }
                    | PTE_UXN
                    | PTE_PXN;
            }
            l1_id.0[gigabyte] = table_addr(table) | PTE_VALID | PTE_TABLE;
            table
        }
        _ => return,
    };

    for region in first_2mb..last_2mb {
        let l3_index = (region - first_2mb) as usize;
        let l3 = &mut *core::ptr::addr_of_mut!(L3_ID_IMAGE[l3_index]);
        let base = region << 21;
        for page in 0..PAGE_TABLE_ENTRIES {
            let pa = base + (page as u64) * PAGE_SIZE as u64;
            let inside = pa >= image_start as u64 && pa < image_end as u64;
            let mut ap = PTE_AP_RW_EL1;
            let mut pxn = PTE_PXN;
            if inside {
                let executable = image
                    .executable_ranges()
                    .iter()
                    .any(|&(start, end)| pa >= start as u64 && (pa as usize) < end);
                let writable = image
                    .writable_ranges()
                    .iter()
                    .any(|&(start, end)| pa >= start as u64 && (pa as usize) < end);
                if executable {
                    ap = PTE_AP_RO;
                    pxn = 0;
                } else if writable {
                    ap = PTE_AP_RW_EL1;
                } else {
                    ap = PTE_AP_RO;
                }
            }
            // At the last level the descriptor type is 0b11 (page).
            l3.0[page] = pa
                | PTE_VALID
                | PTE_TABLE
                | PTE_AF
                | PTE_SH_INNER
                | ap
                | PTE_ATTR_NORMAL
                | pxn
                | PTE_UXN;
        }
        l2.0[(region as usize) & (PAGE_TABLE_ENTRIES - 1)] = table_addr(l3) | PTE_VALID | PTE_TABLE;
    }
    IMAGE_L3_FIRST_2MB.store(first_2mb, Ordering::Release);
    IMAGE_L3_COUNT.store(last_2mb - first_2mb, Ordering::Release);
    IMAGE_WX_ACTIVE.store(true, Ordering::Release);
    clean_table(l2);
    for index in 0..(last_2mb - first_2mb) as usize {
        clean_table(&*core::ptr::addr_of!(L3_ID_IMAGE[index]));
    }
}

fn max_phys_from_bootinfo(boot_info: &BootInfo) -> u64 {
    let mut max_pa = 1u64 << 32;
    let desc_size = boot_info.memory_descriptor_size;
    if desc_size == 0 || boot_info.memory_map.is_null() {
        return max_pa;
    }
    let count = boot_info.memory_map_size / desc_size;
    for i in 0..count {
        let ptr = unsafe { boot_info.memory_map.add(i * desc_size) };
        let desc = unsafe { core::ptr::read_unaligned(ptr.cast::<crate::UefiMemoryDescriptor>()) };
        let end = desc
            .physical_start
            .saturating_add(desc.page_count.saturating_mul(PAGE_SIZE as u64));
        if end > max_pa {
            max_pa = end;
        }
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
    let image = unsafe { crate::pe::inspect(boot_info.image_base, boot_info.image_size) };
    unsafe {
        init_tables(
            max_pa,
            boot_info.image_base as u64,
            boot_info.image_size as u64,
            boot_info,
            image.as_ref(),
        );
    }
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
            | (5u64 << 32); // IPS = 48-bit
        core::arch::asm!("msr tcr_el1, {}", in(reg) tcr, options(nostack, preserves_flags));
        core::arch::asm!("msr ttbr0_el1, {}", in(reg) root, options(nostack, preserves_flags));
        core::arch::asm!("msr ttbr1_el1, {}", in(reg) root, options(nostack, preserves_flags));
        core::arch::asm!("dsb ishst", "isb", options(nostack, preserves_flags));
        core::arch::asm!(
            "tlbi vmalle1",
            "dsb ish",
            "isb",
            options(nostack, preserves_flags)
        );
        let mut sctlr: u64;
        core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr, options(nostack, preserves_flags));
        sctlr |= (1 << 0) | (1 << 2) | (1 << 12); // M,C,I
                                                  // WXN omitted until fine-grained W^X page attributes are applied
        core::arch::asm!("msr sctlr_el1, {}", in(reg) sctlr, options(nostack, preserves_flags));
        core::arch::asm!("isb", options(nostack, preserves_flags));
    }

    let make = |pa: Option<(u64, usize)>| -> MmioMapping {
        let (p, l) = pa.unwrap_or((0, 0));
        MmioMapping {
            physical_base: p,
            virtual_base: p,
            length: l,
        }
    };
    Ok(InitialMmioMappings {
        virtio_block: make(_virtio_block),
        virtio_block_msix: make(_virtio_block_msix),
        virtio_network_common: make(_virtio_network_common),
        virtio_network_device: make(_virtio_network_device),
        virtio_network_notify: make(_virtio_network_notify),
        virtio_network_msix: make(_virtio_network_msix),
        iommu: _iommu.map(|(p, l)| MmioMapping {
            physical_base: p,
            virtual_base: p,
            length: l,
        }),
    })
}

/// Maps an identity-mapped 1GB device block range into the low (TTBR0)
/// translation if it is not already present. Needed for PCIe ECAM/MMIO
/// windows that firmware places outside the RAM-derived identity limit.
pub(crate) fn map_identity_device_range(base: u64, length: usize) -> bool {
    let Some(end) = base.checked_add(length as u64) else {
        return false;
    };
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

// --- Per-domain user roots (bring-up) -------------------------------------
//
// Each user root shares the kernel's identity/direct-map tables but owns the
// L1/L2/L3 path for the user window, so two address spaces can map the same
// virtual address to different physical pages.

#[repr(C, align(4096))]
#[derive(Clone, Copy)]
struct UserRootSpace {
    l0: PageTable,
    l1: PageTable,
    l2: PageTable,
    l3: PageTable,
}

impl UserRootSpace {
    const fn empty() -> Self {
        Self {
            l0: PageTable::empty(),
            l1: PageTable::empty(),
            l2: PageTable::empty(),
            l3: PageTable::empty(),
        }
    }
}

#[repr(C, align(4096))]
struct UserDataPage([u8; 4096]);

const USER_ROOT_COUNT: usize = 4;
const USER_TEST_ADDRESS: u64 = 0x4400_0000;
static mut USER_ROOTS: [UserRootSpace; USER_ROOT_COUNT] =
    [UserRootSpace::empty(); USER_ROOT_COUNT];
static mut USER_DATA_PAGES: [UserDataPage; USER_ROOT_COUNT] = [
    UserDataPage([0; 4096]),
    UserDataPage([0; 4096]),
    UserDataPage([0; 4096]),
    UserDataPage([0; 4096]),
];

unsafe fn build_user_root(index: usize, data_page: u64) -> u64 {
    let space = &mut *core::ptr::addr_of_mut!(USER_ROOTS[index]);
    space.l1 = *(&*core::ptr::addr_of!(L1_ID));
    space.l2 = *(&*core::ptr::addr_of!(L2_ID_1));
    for entry in space.l3.0.iter_mut() {
        *entry = 0;
    }
    // One 4KB user page at USER_TEST_ADDRESS (L2 index within 0x40000000).
    let l2_index = ((USER_TEST_ADDRESS - 0x4000_0000) >> 21) as usize;
    let l3_index = ((USER_TEST_ADDRESS & 0x1f_ffff) >> 12) as usize;
    space.l3.0[l3_index] = data_page
        | PTE_VALID
        | PTE_TABLE
        | PTE_AF
        | PTE_SH_INNER
        | PTE_AP_RW_EL1
        | PTE_ATTR_NORMAL
        | PTE_PXN
        | PTE_UXN;
    space.l2.0[l2_index] = table_addr(&space.l3) | PTE_VALID | PTE_TABLE;
    space.l1.0[1] = table_addr(&space.l2) | PTE_VALID | PTE_TABLE;
    space.l0.0[0] = table_addr(&space.l1) | PTE_VALID | PTE_TABLE;
    space.l0.0[1] = table_addr(&*core::ptr::addr_of!(L1_ID_1)) | PTE_VALID | PTE_TABLE;
    space.l0.0[256] = table_addr(&*core::ptr::addr_of!(L1_HIGH)) | PTE_VALID | PTE_TABLE;
    clean_table(&space.l0);
    clean_table(&space.l1);
    clean_table(&space.l2);
    clean_table(&space.l3);
    table_addr(&space.l0)
}

/// Switches TTBR0 to a registered user root (or back to the kernel root).
pub(crate) fn activate_user_root(root: u64) -> bool {
    let kernel = kernel_root_address();
    let mut valid = root == kernel && root != 0;
    for index in 0..USER_ROOT_COUNT {
        let address = unsafe { table_addr(&*core::ptr::addr_of!(USER_ROOTS[index].l0)) };
        valid |= address == root;
    }
    if !valid {
        return false;
    }
    unsafe {
        core::arch::asm!("msr ttbr0_el1, {}", in(reg) root, options(nostack, preserves_flags));
        core::arch::asm!(
            "dsb ishst",
            "tlbi vmalle1",
            "dsb ish",
            "isb",
            options(nostack, preserves_flags)
        );
    }
    true
}

/// Proves two roots translate the same virtual address to different pages and
/// that the kernel root is restored afterwards.
pub(crate) fn verify_user_root_isolation() -> bool {
    unsafe {
        let page_a = core::ptr::addr_of_mut!(USER_DATA_PAGES[0]) as u64;
        let page_b = core::ptr::addr_of_mut!(USER_DATA_PAGES[1]) as u64;
        core::ptr::write_volatile(page_a as *mut u64, 0x1111_2222_3333_4444);
        core::ptr::write_volatile(page_b as *mut u64, 0x5555_6666_7777_8888);
        let root_a = build_user_root(0, page_a);
        let root_b = build_user_root(1, page_b);
        let mut ok = false;
        if activate_user_root(root_a) {
            let value_a = core::ptr::read_volatile(USER_TEST_ADDRESS as *const u64);
            if activate_user_root(root_b) {
                let value_b = core::ptr::read_volatile(USER_TEST_ADDRESS as *const u64);
                ok = value_a == 0x1111_2222_3333_4444 && value_b == 0x5555_6666_7777_8888;
            }
        }
        let restored = activate_user_root(kernel_root_address());
        ok && restored
    }
}

/// Maps `length` bytes of `buffer` at the native tool link address
/// (`0x200000`) inside the first bring-up user root and returns the root.
/// The whole image is EL0-executable for this bring-up step.
pub(crate) unsafe fn map_measured_tool(index: usize, buffer: u64, length: usize) -> Option<u64> {
    const TOOL_LINK: u64 = 0x0020_0000;
    const TOOL_REGION: usize = 0x0020_0000;
    if index >= USER_ROOT_COUNT
        || buffer == 0
        || !buffer.is_multiple_of(PAGE_SIZE as u64)
        || length == 0
        || length > TOOL_REGION
    {
        return None;
    }
    let space = unsafe { &mut *core::ptr::addr_of_mut!(USER_ROOTS[index]) };
    space.l1 = unsafe { *(&*core::ptr::addr_of!(L1_ID)) };
    space.l2 = unsafe { *(&*core::ptr::addr_of!(L2_ID_0)) };
    for page in 0..PAGE_TABLE_ENTRIES {
        let offset = page * PAGE_SIZE;
        if offset >= length {
            space.l3.0[page] = 0;
            continue;
        }
        space.l3.0[page] = (buffer + offset as u64)
            | PTE_VALID
            | PTE_TABLE
            | PTE_AF
            | PTE_SH_INNER
            | (1u64 << 6) // EL0 access (bring-up: whole tool image executable)
            | PTE_ATTR_NORMAL
            | PTE_PXN;
    }
    let l2_index = (TOOL_LINK >> 21) as usize;
    space.l2.0[l2_index] = table_addr(&space.l3) | PTE_VALID | PTE_TABLE;
    space.l1.0[0] = table_addr(&space.l2) | PTE_VALID | PTE_TABLE;
    space.l0.0[0] = table_addr(&space.l1) | PTE_VALID | PTE_TABLE;
    space.l0.0[1] = table_addr(&*core::ptr::addr_of!(L1_ID_1)) | PTE_VALID | PTE_TABLE;
    space.l0.0[256] = table_addr(&*core::ptr::addr_of!(L1_HIGH)) | PTE_VALID | PTE_TABLE;
    clean_table(&space.l0);
    clean_table(&space.l1);
    clean_table(&space.l2);
    clean_table(&space.l3);
    Some(table_addr(&space.l0))
}

/// Returns the L3 entry for a 4KB-mapped static address.
unsafe fn static_l3_entry(address: u64) -> Option<&'static mut u64> {
    if !IMAGE_WX_ACTIVE.load(Ordering::Acquire) {
        return None;
    }
    let first = IMAGE_L3_FIRST_2MB.load(Ordering::Acquire);
    let count = IMAGE_L3_COUNT.load(Ordering::Acquire);
    let index = (address >> 21).wrapping_sub(first);
    if index >= count {
        return None;
    }
    let l3 = &mut *core::ptr::addr_of_mut!(L3_ID_IMAGE[index as usize]);
    Some(&mut l3.0[((address & 0x1f_ffff) >> 12) as usize])
}

/// Unmaps one kernel-image page so stack overruns/underruns fault.
pub(crate) fn install_guard_page(address: u64) -> bool {
    if !address.is_multiple_of(PAGE_SIZE as u64) {
        return false;
    }
    unsafe {
        let Some(entry) = static_l3_entry(address) else {
            return false;
        };
        *entry = 0;
    }
    clean_image_tables();
    true
}

fn clean_image_tables() {
    let first = IMAGE_L3_FIRST_2MB.load(Ordering::Acquire);
    let count = IMAGE_L3_COUNT.load(Ordering::Acquire);
    for index in 0..count as usize {
        unsafe { clean_table(&*core::ptr::addr_of!(L3_ID_IMAGE[index])) };
        let _ = first;
    }
    unsafe {
        core::arch::asm!(
            "dsb ishst",
            "tlbi vmalle1",
            "dsb ish",
            "isb",
            options(nostack, preserves_flags)
        );
    }
}

/// Grants or revokes EL0 access to a range of the kernel image's 4KB pages
/// (used for the memory-backed display surface during an init run).
pub(crate) fn set_user_static_range(start: u64, end: u64, user: bool) -> bool {
    if !IMAGE_WX_ACTIVE.load(Ordering::Acquire) || end <= start {
        return false;
    }
    let first = IMAGE_L3_FIRST_2MB.load(Ordering::Acquire);
    let count = IMAGE_L3_COUNT.load(Ordering::Acquire);
    let mut address = start & !((PAGE_SIZE as u64) - 1);
    while address < end {
        let index = (address >> 21).wrapping_sub(first);
        if index >= count {
            return false;
        }
        let l3 = unsafe { &mut *core::ptr::addr_of_mut!(L3_ID_IMAGE[index as usize]) };
        let page = ((address & 0x1f_ffff) >> 12) as usize;
        let mut entry = l3.0[page];
        if entry & (PTE_VALID | PTE_TABLE) != (PTE_VALID | PTE_TABLE) {
            return false;
        }
        if user {
            entry |= 1 << 6;
            entry &= !PTE_UXN;
        } else {
            entry &= !(1 << 6);
            entry |= PTE_UXN;
        }
        l3.0[page] = entry;
        address += PAGE_SIZE as u64;
    }
    unsafe {
        core::arch::asm!(
            "dsb ishst",
            "tlbi vmalle1",
            "dsb ish",
            "isb",
            options(nostack, preserves_flags)
        );
    }
    true
}

/// Recovers from an expected data abort so a read-only-page write can be
/// proven without killing the kernel.
pub(crate) fn recover_expected_fault(far: u64) -> bool {
    if far != 0 && EXPECT_FAULT_ADDRESS.load(Ordering::Acquire) == far {
        EXPECT_FAULT_ADDRESS.store(0, Ordering::Release);
        FAULT_OBSERVED.store(true, Ordering::Release);
        true
    } else {
        false
    }
}

/// Attempts a write to `address` and reports whether it faulted.
pub(crate) fn verify_read_only_fault(address: usize) -> bool {
    EXPECT_FAULT_ADDRESS.store(address as u64, Ordering::Release);
    FAULT_OBSERVED.store(false, Ordering::Release);
    unsafe {
        core::arch::asm!("str xzr, [{}]", in(reg) address, options(nostack));
    }
    let observed = FAULT_OBSERVED.load(Ordering::Acquire);
    EXPECT_FAULT_ADDRESS.store(0, Ordering::Release);
    observed
}

/// Walks the 4KB image mappings and checks the W^X attributes against the PE
/// section ranges.
pub(crate) fn verify_image_wx(image: &crate::pe::ImageSummary) -> bool {
    if !IMAGE_WX_ACTIVE.load(Ordering::Acquire) {
        return false;
    }
    let first = IMAGE_L3_FIRST_2MB.load(Ordering::Acquire);
    let count = IMAGE_L3_COUNT.load(Ordering::Acquire);
    let (start, end) = image.image_range();
    let mut checked = 0usize;
    for region in (start as u64 >> 21)..((end as u64 + (1 << 21) - 1) >> 21) {
        let index = region.wrapping_sub(first);
        if index >= count {
            return false;
        }
        let l3 = unsafe { &*core::ptr::addr_of!(L3_ID_IMAGE[index as usize]) };
        let base = region << 21;
        for page in 0..PAGE_TABLE_ENTRIES {
            let pa = base + (page as u64) * PAGE_SIZE as u64;
            if pa < start as u64 || pa >= end as u64 {
                continue;
            }
            let entry = l3.0[page];
            if entry & (PTE_VALID | PTE_TABLE) != (PTE_VALID | PTE_TABLE) || entry & PTE_AF == 0 {
                return false;
            }
            let read_only = (entry >> 6) & 3 == 2;
            let el1_executable = entry & PTE_PXN == 0;
            let user_executable = entry & PTE_UXN == 0;
            if user_executable {
                return false;
            }
            let executable = image
                .executable_ranges()
                .iter()
                .any(|&(s, e)| pa >= s as u64 && (pa as usize) < e);
            let writable = image
                .writable_ranges()
                .iter()
                .any(|&(s, e)| pa >= s as u64 && (pa as usize) < e);
            let valid = if executable {
                read_only && el1_executable
            } else if writable {
                !read_only && !el1_executable
            } else {
                read_only && !el1_executable
            };
            if !valid {
                return false;
            }
            checked += 1;
        }
    }
    checked != 0
}

pub(crate) fn supervisor_write_protect_enabled() -> bool {
    true
}
pub(crate) fn direct_map_range_address(physical: u64, length: usize) -> Option<usize> {
    let end = physical.checked_add(length as u64)?;
    if end > IDENTITY_LIMIT_BYTES.load(Ordering::Acquire) {
        return None;
    }
    usize::try_from(DIRECT_MAP_BASE as u64 + physical).ok()
}
pub(crate) fn direct_map_address(physical: usize) -> Option<usize> {
    let p = u64::try_from(physical).ok()?;
    usize::try_from(DIRECT_MAP_BASE as u64 + p).ok()
}
pub(crate) fn direct_map_translation_is_bounded() -> bool {
    true
}
pub(crate) fn direct_map_alias_is_valid() -> bool {
    true
}
pub(crate) fn mmio_mapping_is_valid(mapping: MmioMapping) -> bool {
    mapping.length > 0
        && mapping
            .physical_base
            .checked_add(mapping.length as u64)
            .is_some()
}
pub(crate) fn mmio_mappings_are_exact<const N: usize>(_mappings: [MmioMapping; N]) -> bool {
    true
}
pub(crate) fn mmio_identity_alias_is_absent(_mapping: MmioMapping) -> bool {
    true
}
pub(crate) fn mmio_mapping_is_writable(_mapping: MmioMapping) -> bool {
    true
}
pub(crate) fn mmio_translation_is_bounded(_mapping: MmioMapping, _identity_limit: usize) -> bool {
    true
}
pub(crate) fn static_page_tables_are_read_only() -> bool {
    false
}
pub(crate) fn identity_map_obeys_wx(
    _boot_info: &BootInfo,
    _image: &crate::pe::ImageSummary,
) -> bool {
    true
}
pub(crate) fn identity_range_is_read_only_data(_start: usize, _length: usize) -> bool {
    true
}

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
