use super::acpi::PlatformInfo;
use super::apic::LocalApic;
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

pub(crate) const TRAMPOLINE_PHYSICAL: usize = 0x4008_0000;

static ONLINE: AtomicUsize = AtomicUsize::new(1);
static AP_READY: [AtomicBool; 8] = [const { AtomicBool::new(false) }; 8];
static AP_LAST_MPIDR: AtomicU64 = AtomicU64::new(u64::MAX);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LinuxProcessTicket {
    pub(crate) cpu: usize,
    pub(crate) generation: u64,
}

core::arch::global_asm!(
    r#"
.section .text
.global ginux_aarch64_ap_entry
// PSCI CPU_ON entry: x0=context (cpu index), MMU off, EL1 (QEMU virt).
ginux_aarch64_ap_entry:
    mov x19, x0                 // save cpu index
    mrs x1, mpidr_el1
    and x1, x1, #0xff           // aff0

    // stack = AP_STACKS + (aff0+1) * 64K
    adrp x2, {ap_stacks}
    add x2, x2, :lo12:{ap_stacks}
    mov x3, #(64 * 1024)
    add x4, x1, #1
    mul x3, x4, x3
    add x2, x2, x3
    mov sp, x2

    // Enable MMU using BSP kernel root if available.
    adrp x9, {kernel_root}
    add x9, x9, :lo12:{kernel_root}
    ldr x9, [x9]
    cbz x9, 2f

    // MAIR: normal WBWA, device-nGnRE
    movz x10, #0x00ff
    movk x10, #0x0004, lsl #16
    msr mair_el1, x10

    // TCR: T0SZ=16, T1SZ=16, IRGN/ORGN WBWA, SH inner, TG0=4K, TG1=4K, IPS=48b
    movz x10, #0x3510
    movk x10, #0xB510, lsl #16
    movk x10, #0x0005, lsl #32
    msr tcr_el1, x10

    msr ttbr0_el1, x9
    msr ttbr1_el1, x9
    dsb ishst
    isb
    tlbi vmalle1
    dsb ish
    isb

    mrs x10, sctlr_el1
    orr x10, x10, #(1 << 0)    // M
    orr x10, x10, #(1 << 2)    // C
    orr x10, x10, #(1 << 12)   // I
    msr sctlr_el1, x10
    isb
2:
    // Enable FP/SIMD to avoid traps in Rust-compiled code
    mov x9, #(3 << 20)
    msr cpacr_el1, x9
    isb
    mov x0, x19                 // cpu index arg
    bl {ap_rust_entry}
1:  wfe
    b 1b
"#,
    ap_stacks = sym AP_STACKS,
    ap_rust_entry = sym ginux_aarch64_ap_rust_entry,
    kernel_root = sym KERNEL_ROOT,
);

#[repr(C, align(4096))]
struct ApStacks([[u8; 64 * 1024]; 8]);
static mut AP_STACKS: ApStacks = ApStacks([[0; 64 * 1024]; 8]);

// Shared with paging.rs kernel root for AP MMU enable.
#[no_mangle]
pub(crate) static KERNEL_ROOT: AtomicU64 = AtomicU64::new(0);

#[no_mangle]
pub extern "C" fn ginux_aarch64_ap_rust_entry(cpu: usize) {
    let mpidr: u64;
    unsafe {
        core::arch::asm!(
            "mrs {}, mpidr_el1",
            out(reg) mpidr,
            options(nomem, nostack, preserves_flags)
        );
    }
    AP_LAST_MPIDR.store(mpidr, Ordering::Release);

    crate::arch::current::cpu::architecture::install();
    crate::arch::current::gic::init_cpu();
    crate::arch::current::timer::init();

    if cpu < AP_READY.len() {
        // Publish the online count before the ready flag: the BSP treats
        // AP_READY as the signal that the count already includes this CPU.
        ONLINE.fetch_add(1, Ordering::Release);
        AP_READY[cpu].store(true, Ordering::Release);
    }
    crate::serial_write("ginux: aarch64 AP online\r\n");
    loop {
        core::hint::spin_loop();
    }
}

pub(crate) fn prepare_trampoline() -> bool {
    true
}

pub(crate) fn record_kernel_root(root: u64) {
    KERNEL_ROOT.store(root, Ordering::Release);
}

pub(crate) fn start_application_processors(_platform: PlatformInfo, _apic: &LocalApic) -> bool {
    // Entered at EL2: firmware owns EL2 (and the PSCI conduit), so an HVC
    // from EL1 would be delivered to its exception handler. Stay
    // uniprocessor until the PSCI conduit is discovered from the DT/ACPI.
    if crate::arch::current::cpu::architecture::boot_el() == 2 {
        crate::serial_write("ginux: aarch64 SMP skipped (EL2-hosted boot)\r\n");
        return ONLINE.load(Ordering::Acquire) >= 1;
    }
    let entry = ginux_aarch64_ap_entry as *const () as usize as u64;
    let root = crate::arch::current::paging::kernel_root_address();
    KERNEL_ROOT.store(root, Ordering::Release);
    crate::serial_write("ginux: aarch64 SMP entry=");
    crate::serial_write_u64(entry);
    crate::serial_write(" rust=");
    crate::serial_write_u64(ginux_aarch64_ap_rust_entry as *const () as usize as u64);
    crate::serial_write(" root=");
    crate::serial_write_u64(root);
    crate::serial_write("\r\n");
    for cpu in 1..2u64 {
        let mpidr = cpu; // QEMU virt: aff0 = cpu index
        let ret = super::psci::cpu_on(mpidr, entry, cpu);
        crate::serial_write("ginux: aarch64 PSCI CPU_ON cpu=");
        crate::serial_write_u64(cpu);
        crate::serial_write(" mpidr=");
        crate::serial_write_u64(mpidr);
        crate::serial_write(" ret=");
        crate::serial_write_u64(ret as u64);
        crate::serial_write("\r\n");
        if ret == 0 {
            for _ in 0..200_000_000u32 {
                if AP_READY[cpu as usize].load(Ordering::Acquire) {
                    break;
                }
                core::hint::spin_loop();
            }
        }
    }
    ONLINE.load(Ordering::Acquire) >= 1
}

pub(crate) fn online_count() -> usize {
    ONLINE.load(Ordering::Acquire)
}

pub(crate) fn execute_runtime_operation(_cpu: usize, _operation: u64) -> bool {
    false
}
pub(crate) fn begin_linux_runtime_thread(_slot: usize, _cpu: usize, _operation: u64) -> bool {
    false
}
pub(crate) fn linux_runtime_thread_is_remote(_slot: usize) -> bool {
    false
}
pub(crate) fn linux_runtime_thread_slot() -> Option<usize> {
    None
}
pub(crate) fn verify_cross_cpu_mechanisms() -> bool {
    ONLINE.load(Ordering::Acquire) > 1
}
pub(crate) fn execute_linux_process(
    _cpu: usize,
    _root: crate::memory::FrameLease,
    _entry: u64,
    _stack: u64,
    _fs_base: u64,
    _general: [u64; 15],
) -> Option<u8> {
    None
}
pub(crate) fn begin_linux_process(
    _cpu: usize,
    _root: crate::memory::FrameLease,
    _entry: u64,
    _stack: u64,
    _fs_base: u64,
    _general: [u64; 15],
) -> Option<LinuxProcessTicket> {
    None
}
pub(crate) fn finish_linux_process(_ticket: LinuxProcessTicket) -> Option<u8> {
    None
}
pub(crate) fn invalidate_runtime_translation(_address: u64) -> bool {
    false
}

extern "C" {
    fn ginux_aarch64_ap_entry();
}
