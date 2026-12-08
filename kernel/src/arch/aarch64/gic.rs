//! Minimal GICv2/GICv3 driver for QEMU virt (AArch64).

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

const GICD_BASE: usize = 0x0800_0000;
const GICC_BASE: usize = 0x0801_0000;
const GICR_BASE: usize = 0x080A_0000;

const GICD_CTLR: usize = 0x000;
const GICD_TYPER: usize = 0x004;
const GICD_ISENABLER: usize = 0x100;
const GICD_IGROUPR: usize = 0x080;
const GICD_IPRIORITYR: usize = 0x400;
const GICD_ITARGETSR: usize = 0x800;
const GICD_ICACTIVER: usize = 0x380;

const GICC_CTLR: usize = 0x000;
const GICC_PMR: usize = 0x004;
const GICC_IAR: usize = 0x00c;
const GICC_EOIR: usize = 0x010;

// GICv3 redistributor
const GICR_CTLR: usize = 0x0000;
const GICR_WAKER: usize = 0x0014;
const GICR_SGI_BASE: usize = 0x10000;
const GICR_ISENABLER0: usize = GICR_SGI_BASE + 0x100;
const GICR_IPRIORITYR: usize = GICR_SGI_BASE + 0x400;
const GICR_IGROUPR0: usize = GICR_SGI_BASE + 0x080;
const GICR_ICACTIVER0: usize = GICR_SGI_BASE + 0x380;

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static VERSION: AtomicU8 = AtomicU8::new(0); // 2 or 3

unsafe fn mmio_write32(base: usize, offset: usize, value: u32) {
    write_volatile((base + offset) as *mut u32, value);
}
unsafe fn mmio_read32(base: usize, offset: usize) -> u32 {
    read_volatile((base + offset) as *const u32)
}

fn gicv3() -> bool {
    VERSION.load(Ordering::Acquire) == 3
}

unsafe fn gicd_write(o: usize, v: u32) {
    mmio_write32(GICD_BASE, o, v);
}
unsafe fn gicd_read(o: usize) -> u32 {
    mmio_read32(GICD_BASE, o)
}
unsafe fn gicc_write(o: usize, v: u32) {
    mmio_write32(GICC_BASE, o, v);
}
unsafe fn gicc_read(o: usize) -> u32 {
    mmio_read32(GICC_BASE, o)
}

unsafe fn icc_sre_el1_write(v: u64) {
    core::arch::asm!("msr icc_sre_el1, {}", in(reg) v, options(nostack, preserves_flags));
}
unsafe fn icc_pmr_el1_write(v: u64) {
    core::arch::asm!("msr icc_pmr_el1, {}", in(reg) v, options(nostack, preserves_flags));
}
unsafe fn icc_igrpen1_el1_write(v: u64) {
    core::arch::asm!("msr icc_igrpen1_el1, {}", in(reg) v, options(nostack, preserves_flags));
}
unsafe fn icc_iar1_el1_read() -> u64 {
    let v: u64;
    core::arch::asm!("mrs {}, icc_iar1_el1", out(reg) v, options(nostack, preserves_flags));
    v
}
unsafe fn icc_eoir1_el1_write(v: u64) {
    core::arch::asm!("msr icc_eoir1_el1, {}", in(reg) v, options(nostack, preserves_flags));
}
unsafe fn icc_ap0r0_write(v: u64) {
    core::arch::asm!("msr icc_ap0r0_el1, {}", in(reg) v, options(nostack, preserves_flags));
}
unsafe fn icc_ap1r0_write(v: u64) {
    core::arch::asm!("msr icc_ap1r0_el1, {}", in(reg) v, options(nostack, preserves_flags));
}
unsafe fn icc_ctlr_el1_write(v: u64) {
    core::arch::asm!("msr icc_ctlr_el1, {}", in(reg) v, options(nostack, preserves_flags));
}

unsafe fn init_gicv3() -> bool {
    // Wake redistributor 0
    let mut waker = mmio_read32(GICR_BASE, GICR_WAKER);
    waker &= !(1 << 1); // clear ProcessorSleep
    mmio_write32(GICR_BASE, GICR_WAKER, waker);
    for _ in 0..100000 {
        if mmio_read32(GICR_BASE, GICR_WAKER) & (1 << 2) == 0 {
            break;
        }
        core::hint::spin_loop();
    }

    let typer = gicd_read(GICD_TYPER);
    let it_lines = ((typer & 0x1f) + 1) as usize;
    gicd_write(GICD_CTLR, 0);
    for i in 0..it_lines {
        gicd_write(GICD_ISENABLER + i * 4, 0);
        gicd_write(GICD_IGROUPR + i * 4, 0xffffffff);
    }
    for i in 0..(it_lines * 8).min(1020) {
        let reg = GICD_IPRIORITYR + (i & !3);
        let shift = (i & 3) * 8;
        let mut v = gicd_read(reg);
        v &= !(0xff << shift);
        v |= 0xa0 << shift;
        gicd_write(reg, v);
    }
    // SGI/PPI for redistributor 0
    mmio_write32(GICR_BASE, GICR_IGROUPR0, 0xffffffff);
    for i in 0..32u32 {
        let reg = GICR_IPRIORITYR + ((i as usize / 4) * 4);
        let shift = (i % 4) * 8;
        let mut v = mmio_read32(GICR_BASE, reg);
        v &= !(0xff << shift);
        v |= 0xa0 << shift;
        mmio_write32(GICR_BASE, reg, v);
    }

    // Drop any active state inherited from firmware so a stale active
    // priority cannot block new interrupts.
    for i in 0..it_lines {
        gicd_write(GICD_ICACTIVER + i * 4, 0xffff_ffff);
    }
    gicd_write(GICD_CTLR, 2); // EnableGrp1NS
    icc_sre_el1_write(1);
    icc_ctlr_el1_write(0); // EOImode=0, no common binary point
    icc_ap0r0_write(0);
    icc_ap1r0_write(0);
    icc_pmr_el1_write(0xff);
    icc_igrpen1_el1_write(1);
    true
}

unsafe fn init_gicv2() -> bool {
    let typer = gicd_read(GICD_TYPER);
    let it_lines = ((typer & 0x1f) + 1) as usize;
    gicd_write(GICD_CTLR, 0);
    for i in 0..it_lines {
        gicd_write(GICD_ISENABLER + i * 4, 0);
    }
    for i in 0..(it_lines * 8).min(1020) {
        let byte_off = i;
        let reg = GICD_IPRIORITYR + (byte_off & !3);
        let shift = (byte_off & 3) * 8;
        let mut v = gicd_read(reg);
        v &= !(0xff << shift);
        v |= 0xa0 << shift;
        gicd_write(reg, v);
        let reg_t = GICD_ITARGETSR + (byte_off & !3);
        let mut vt = gicd_read(reg_t);
        vt &= !(0xff << shift);
        vt |= 0x01 << shift;
        gicd_write(reg_t, vt);
    }
    gicd_write(GICD_CTLR, 1);
    gicc_write(GICC_PMR, 0xf0);
    gicc_write(GICC_CTLR, 1);
    true
}

fn cpu_index() -> usize {
    let mpidr: u64;
    unsafe {
        core::arch::asm!("mrs {}, mpidr_el1", out(reg) mpidr, options(nomem, nostack, preserves_flags));
    }
    (mpidr & 0xff) as usize
}

unsafe fn init_gicv3_cpu() {
    let base = GICR_BASE + cpu_index() * 0x20_000;
    let mut waker = mmio_read32(base, GICR_WAKER);
    waker &= !(1 << 1);
    mmio_write32(base, GICR_WAKER, waker);
    for _ in 0..100000 {
        if mmio_read32(base, GICR_WAKER) & (1 << 2) == 0 {
            break;
        }
        core::hint::spin_loop();
    }
    mmio_write32(base, GICR_IGROUPR0, 0xffff_ffff);
    mmio_write32(base, GICR_ICACTIVER0, 0xffff_ffff);
    for i in 0..32u32 {
        let reg = GICR_IPRIORITYR + ((i as usize / 4) * 4);
        let shift = (i % 4) * 8;
        let mut v = mmio_read32(base, reg);
        v &= !(0xff << shift);
        v |= 0xa0 << shift;
        mmio_write32(base, reg, v);
    }
    icc_sre_el1_write(1);
    icc_pmr_el1_write(0xff);
    icc_igrpen1_el1_write(1);
}

unsafe fn init_gicv2_cpu() {
    gicc_write(GICC_PMR, 0xf0);
    gicc_write(GICC_CTLR, 1);
}

pub(crate) fn init_cpu() {
    if !INITIALIZED.load(Ordering::Acquire) {
        return;
    }
    unsafe {
        if gicv3() {
            init_gicv3_cpu();
        } else {
            init_gicv2_cpu();
        }
    }
}

pub(crate) fn init() -> bool {
    unsafe {
        let pidr2 = mmio_read32(GICD_BASE, 0x0FE8);
        let mut arch = (pidr2 >> 4) & 0xf;
        if arch == 0 {
            // Some implementations expose ID registers in the 64KB alias.
            let pidr2_hi = mmio_read32(GICD_BASE, 0xFFE8);
            let arch_hi = (pidr2_hi >> 4) & 0xf;
            if arch_hi >= 3 {
                arch = arch_hi;
            }
        }
        crate::serial_write("ginux: aarch64 GICD_PIDR2=");
        crate::serial_write_u64(pidr2 as u64);
        crate::serial_write(" arch=");
        crate::serial_write_u64(arch as u64);
        crate::serial_write("\r\n");
        let ok = if arch >= 3 {
            VERSION.store(3, Ordering::Release);
            init_gicv3()
        } else {
            VERSION.store(2, Ordering::Release);
            init_gicv2()
        };
        if ok {
            // The distributor and CPU interface are usable before the ITS
            // self-test, which needs to acknowledge a real LPI.
            INITIALIZED.store(true, Ordering::Release);
            if gicv3() {
                // QEMU virt GICv3 commonly exposes ITS at 0x0808_0000.
                let its_typer = mmio_read32(0x0808_0000, 0x0008);
                crate::serial_write("ginux: aarch64 ITS typer=");
                crate::serial_write_u64(its_typer as u64);
                if its_typer == 0 {
                    crate::serial_write(" (not present)\r\n");
                } else {
                    crate::serial_write(" (detected)\r\n");
                    init_its();
                }
            }
        }
        ok
    }
}

fn gicr_base_for_cpu() -> usize {
    GICR_BASE + cpu_index() * 0x20_000
}

pub(crate) fn enable_irq(irq: u32) {
    if !INITIALIZED.load(Ordering::Acquire) {
        return;
    }
    unsafe {
        if irq < 32 && gicv3() {
            mmio_write32(gicr_base_for_cpu(), GICR_ISENABLER0, 1u32 << (irq % 32));
        } else {
            let reg = GICD_ISENABLER + ((irq as usize / 32) * 4);
            mmio_write32(GICD_BASE, reg, 1u32 << (irq % 32));
        }
    }
}

pub(crate) fn acknowledge() -> u32 {
    if !INITIALIZED.load(Ordering::Acquire) {
        return 1023;
    }
    unsafe {
        if gicv3() {
            icc_iar1_el1_read() as u32 & 0x00ff_ffff
        } else {
            gicc_read(GICC_IAR) & 0x3ff
        }
    }
}

pub(crate) fn end_of_interrupt(irq: u32) {
    if !INITIALIZED.load(Ordering::Acquire) {
        return;
    }
    unsafe {
        if gicv3() {
            icc_eoir1_el1_write((irq & 0x00ff_ffff) as u64);
        } else {
            gicc_write(GICC_EOIR, irq & 0x3ff);
        }
    }
}

pub(crate) fn version() -> u8 {
    VERSION.load(Ordering::Acquire)
}

#[derive(Clone, Copy)]
#[repr(C, align(4096))]
struct ItsPage([u8; 4096]);
static mut ITS_CMDQ: ItsPage = ItsPage([0; 4096]);
static mut ITS_DEVTAB: ItsPage = ItsPage([0; 4096]);
static mut ITS_COLLECT: ItsPage = ItsPage([0; 4096]);
// IDbits=13 => 16KB LPI configuration table.
static mut LPI_PROP: [ItsPage; 4] = [ItsPage([0; 4096]); 4];
// GICR_PENDBASER addresses the pending table at 64KB granularity, so the
// table lives in oversized storage and is aligned at runtime.
#[repr(C, align(4096))]
struct LpiPendingStorage([u8; 65536 + 4096]);
static mut LPI_PEND_STORAGE: LpiPendingStorage = LpiPendingStorage([0; 65536 + 4096]);

fn lpi_pending_address() -> usize {
    let base = core::ptr::addr_of!(LPI_PEND_STORAGE) as usize;
    (base + 65535) & !65535
}
static mut ITS_ITT: ItsPage = ItsPage([0; 4096]);

static ITS_LPI_COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static ITS_LPI_LAST: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

pub(crate) fn record_lpi(irq: u32) {
    ITS_LPI_LAST.store(irq as u64, Ordering::Relaxed);
    ITS_LPI_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn lpi_count() -> u64 {
    ITS_LPI_COUNT.load(Ordering::Relaxed)
}

pub(crate) fn lpi_last() -> u64 {
    ITS_LPI_LAST.load(Ordering::Relaxed)
}

unsafe fn its_write64(base: usize, off: usize, v: u64) {
    mmio_write32(base, off, v as u32);
    mmio_write32(base, off + 4, (v >> 32) as u32);
}
unsafe fn its_read64(base: usize, off: usize) -> u64 {
    (mmio_read32(base, off) as u64) | ((mmio_read32(base, off + 4) as u64) << 32)
}

unsafe fn init_lpi_tables() {
    // Configure redistributor 0 LPI tables (PROPBASER/PENDBASER) then enable LPIs.
    let rd = GICR_BASE;
    let prop = core::ptr::addr_of!(LPI_PROP[0]) as u64;
    let pend = lpi_pending_address() as u64;
    // PROPBASER: PA + InnerShareable + WBWA + IDbits=13 (14 bits => 16K IDs, but 4K page is enough for minimal)
    let mut propbaser: u64 = prop & 0x000F_FFFF_FFFF_F000;
    propbaser |= 0x7 << 7; // InnerCache WBWA
    propbaser |= 1 << 10; // InnerShareable
    propbaser |= 13; // IDbits: 14 bits => 16KB config table
    its_write64(rd, 0x0070, propbaser); // GICR_PROPBASER
    let mut pendbaser: u64 = pend & 0x000F_FFFF_FFFF_F000;
    pendbaser |= 0x7 << 7;
    pendbaser |= 1 << 10;
    its_write64(rd, 0x0078, pendbaser); // GICR_PENDBASER

    // Priority + enabled for LPI 8192 and 8193.
    // Priority + enabled for LPI 8192..8194 (event IDs 0 and 1).
    let lpi_cfg = core::ptr::addr_of_mut!(LPI_PROP[0]) as *mut u8;
    core::ptr::write_volatile(lpi_cfg, 0xA0 | 1);
    core::ptr::write_volatile(lpi_cfg.add(1), 0xA0 | 1);
    core::ptr::write_volatile(lpi_cfg.add(2), 0xA0 | 1);

    // Enable LPIs: GICR_CTLR.EnableLPIs bit 0
    let ctlr = mmio_read32(rd, GICR_CTLR);
    mmio_write32(rd, GICR_CTLR, ctlr | 1);
}

unsafe fn clean_dcache_range(start: *const u8, len: usize) {
    let mut addr = (start as usize) & !63usize;
    let end = (start as usize + len + 63) & !63usize;
    while addr < end {
        core::arch::asm!("dc cvac, {}", in(reg) addr, options(nostack, preserves_flags));
        addr += 64;
    }
    core::arch::asm!("dsb ish", options(nostack, preserves_flags));
}

unsafe fn its_cmd_write(idx: usize, w0: u64, w1: u64, w2: u64, w3: u64) {
    let base = core::ptr::addr_of_mut!(ITS_CMDQ) as *mut u64;
    let o = idx * 4;
    core::ptr::write_volatile(base.add(o), w0);
    core::ptr::write_volatile(base.add(o + 1), w1);
    core::ptr::write_volatile(base.add(o + 2), w2);
    core::ptr::write_volatile(base.add(o + 3), w3);
    clean_dcache_range(base.add(o) as *const u8, 32);
}

unsafe fn init_its() {
    const ITS: usize = 0x0808_0000;
    const GITS_CTLR: usize = 0x0000;
    const GITS_CBASER: usize = 0x0080;
    const GITS_CWRITER: usize = 0x0088;
    const GITS_CREADR: usize = 0x0090;
    const GITS_BASER0: usize = 0x0100;
    const GITS_BASER1: usize = 0x0108;

    let cmdq = core::ptr::addr_of!(ITS_CMDQ) as u64;
    let devtab = core::ptr::addr_of!(ITS_DEVTAB) as u64;
    let collect = core::ptr::addr_of!(ITS_COLLECT) as u64;

    init_lpi_tables();

    mmio_write32(ITS, GITS_CTLR, 0);

    let mut baser0: u64 = (devtab & 0x0000_FFFF_FFFF_F000) as u64;
    baser0 |= 1u64 << 63; // Valid
    baser0 |= 1u64 << 10; // InnerShareable
    baser0 |= 0u64 << 53; // InnerCache
    baser0 |= 0u64 << 59; // OuterCache
    baser0 |= 7u64 << 48; // EntrySize-1 (8 bytes)
    baser0 |= 1u64 << 56; // Type = Devices
    its_write64(ITS, GITS_BASER0, baser0);
    for _ in 0..100000 {
        if (mmio_read32(ITS, GITS_CTLR) & (1 << 31)) == 0 {
            break;
        }
        core::hint::spin_loop();
    } // wait RWP clear

    let mut baser1: u64 = (collect & 0x0000_FFFF_FFFF_F000) as u64;
    baser1 |= 1u64 << 63; // Valid
    baser1 |= 1u64 << 10;
    baser1 |= 0u64 << 53;
    baser1 |= 0u64 << 59;
    baser1 |= 7u64 << 48;
    baser1 |= 4u64 << 56; // Type = Collections
    its_write64(ITS, GITS_BASER1, baser1);
    for _ in 0..100000 {
        if (mmio_read32(ITS, GITS_CTLR) & (1 << 31)) == 0 {
            break;
        }
        core::hint::spin_loop();
    }

    let mut cbaser: u64 = (cmdq & 0x0000_FFFF_FFFF_F000) as u64;
    cbaser |= 1u64 << 63; // Valid
    cbaser |= 1u64 << 10; // InnerShareable
    cbaser |= 0u64 << 53; // InnerCache
    cbaser |= 0u64 << 59; // OuterCache
    cbaser |= 0; // size pages-1
    its_write64(ITS, GITS_CBASER, cbaser);
    its_write64(ITS, GITS_CWRITER, 0);
    for _ in 0..100000 {
        if (mmio_read32(ITS, GITS_CTLR) & (1 << 31)) == 0 {
            break;
        }
        core::hint::spin_loop();
    }

    mmio32_set(ITS, GITS_CTLR, 1);
    let ctlr = mmio_read32(ITS, GITS_CTLR);
    let b0 = its_read64(ITS, GITS_BASER0);
    let b1 = its_read64(ITS, GITS_BASER1);
    let cb = its_read64(ITS, GITS_CBASER);
    crate::serial_write("ginux: aarch64 ITS ctlr=");
    crate::serial_write_u64(ctlr as u64);
    crate::serial_write(" baser0=");
    crate::serial_write_u64(b0);
    crate::serial_write(" baser1=");
    crate::serial_write_u64(b1);
    crate::serial_write(" cbaser=");
    crate::serial_write_u64(cb);
    crate::serial_write("\r\n");

    let typer = its_read64(ITS, 0x0008); // GITS_TYPER
    let devid: u64 = 0x08; // PCIe requester id for bus 0, device 1, function 0
    let itt = core::ptr::addr_of!(ITS_ITT) as u64;
    let lpi: u64 = 8193;
    let mut cmd = 0usize;
    // MAPC: collection 0 targets CPU0. QEMU interprets the RDbase low 16 bits
    // as the PE number even when GITS_TYPER.Physical is set.
    its_cmd_write(cmd, 0x09, 0, 1u64 << 63, 0);
    cmd += 1;
    // MAPD: device 0x08 with two event IDs backed by a flat ITT.
    its_cmd_write(
        cmd,
        0x08 | (devid << 32),
        1,
        (1u64 << 63) | (itt & 0x0000_0fff_ffff_ff00),
        0,
    );
    cmd += 1;
    // MAPTI: event 0 -> LPI 8193, event 1 -> LPI 8194, collection 0.
    its_cmd_write(cmd, 0x0a | (devid << 32), lpi << 32, 0, 0);
    cmd += 1;
    its_cmd_write(cmd, 0x0a | (devid << 32), ((lpi + 1) << 32) | 1, 0, 0);
    cmd += 1;
    // INV: drop cached translations for both events.
    its_cmd_write(cmd, 0x0c | (devid << 32), 0, 0, 0);
    cmd += 1;
    its_cmd_write(cmd, 0x0c | (devid << 32), 1, 0, 0);
    cmd += 1;
    // SYNC: wait for the configuration commands.
    its_cmd_write(cmd, 0x05, 0, 0, 0);
    cmd += 1;
    core::arch::asm!("dsb ishst", options(nostack, preserves_flags));
    its_write64(ITS, GITS_CWRITER, (cmd * 32) as u64);
    for _ in 0..100_000u32 {
        if (its_read64(ITS, GITS_CREADR) as u32) == (cmd * 32) as u32 {
            break;
        }
        core::hint::spin_loop();
    }
    let setup_creadr = its_read64(ITS, GITS_CREADR) as u32;

    // INT: inject event 0; the ITS must translate it to LPI 8193 and signal
    // the CPU interface.
    its_cmd_write(cmd, 0x03 | (devid << 32), 0, 0, 0);
    cmd += 1;
    its_cmd_write(cmd, 0x05, 0, 0, 0);
    cmd += 1;
    core::arch::asm!("dsb ishst", options(nostack, preserves_flags));
    its_write64(ITS, GITS_CWRITER, (cmd * 32) as u64);
    for _ in 0..100_000u32 {
        if (its_read64(ITS, GITS_CREADR) as u32) == (cmd * 32) as u32 {
            break;
        }
        core::hint::spin_loop();
    }
    // The LPI can only be taken with IRQs unmasked; the timer enables them
    // later, so open the window here for the delivery proof.
    core::arch::asm!("msr daifclr, #2", options(nomem, nostack, preserves_flags));
    let creadr = its_read64(ITS, GITS_CREADR) as u32;
    let cwriter = its_read64(ITS, GITS_CWRITER) as u32;
    for _ in 0..100_000u32 {
        if lpi_count() > 0 {
            break;
        }
        core::hint::spin_loop();
    }
    let ctlr2 = mmio_read32(ITS, GITS_CTLR);
    crate::serial_write("ginux: aarch64 ITS cwriter=");
    crate::serial_write_u64(cwriter as u64);
    crate::serial_write(" creadr=");
    crate::serial_write_u64(creadr as u64);
    crate::serial_write(" setup_creadr=");
    crate::serial_write_u64(setup_creadr as u64);
    crate::serial_write(" ctlr2=");
    crate::serial_write_u64(ctlr2 as u64);
    crate::serial_write(" typer=");
    crate::serial_write_u64(typer);
    crate::serial_write(" lpi_count=");
    crate::serial_write_u64(lpi_count());
    crate::serial_write(" lpi_last=");
    crate::serial_write_u64(lpi_last());
    crate::serial_write("\r\n");
    if lpi_count() > 0 {
        crate::serial_write("ginux: aarch64 ITS LPI OK\r\n");
    } else {
        crate::serial_write("ginux: aarch64 ITS LPI FAIL\r\n");
    }
}

unsafe fn mmio32_set(base: usize, off: usize, bits: u32) {
    let v = mmio_read32(base, off);
    mmio_write32(base, off, v | bits);
}
