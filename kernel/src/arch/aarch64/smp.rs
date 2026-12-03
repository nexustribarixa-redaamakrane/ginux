use super::apic::LocalApic;
use super::acpi::PlatformInfo;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(crate) const TRAMPOLINE_PHYSICAL: usize = 0x4008_0000;

static ONLINE: AtomicUsize = AtomicUsize::new(1);
static AP_READY: [AtomicBool; 8] = [const { AtomicBool::new(false) }; 8];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LinuxProcessTicket { pub(crate) cpu: usize, pub(crate) generation: u64 }

core::arch::global_asm!(
    r#"
.section .text
.global ginux_aarch64_ap_entry
ginux_aarch64_ap_entry:
    // x0 = context (cpu index)
    mrs x1, mpidr_el1
    and x1, x1, #0xff
    // set stack: simple per-cpu stack from static array
    adrp x2, {ap_stacks}
    add x2, x2, :lo12:{ap_stacks}
    mov x3, #(64 * 1024)
    add x1, x1, #1
    mul x3, x1, x3
    add x2, x2, x3
    mov sp, x2
    bl {ap_rust_entry}
1:  wfe
    b 1b
"#,
    ap_stacks = sym AP_STACKS,
    ap_rust_entry = sym ginux_aarch64_ap_rust_entry,
);

#[repr(C, align(4096))]
struct ApStacks([[u8; 64 * 1024]; 8]);
static mut AP_STACKS: ApStacks = ApStacks([[0; 64 * 1024]; 8]);

#[no_mangle]
pub extern "C" fn ginux_aarch64_ap_rust_entry(cpu: usize) {
    crate::arch::current::cpu::architecture::install();
    crate::arch::current::gic::init_cpu();
    crate::arch::current::timer::init();
    if cpu < AP_READY.len() {
        AP_READY[cpu].store(true, Ordering::Release);
        ONLINE.fetch_add(1, Ordering::Relaxed);
    }
    loop { core::hint::spin_loop(); }
}

pub(crate) fn prepare_trampoline() -> bool { true }

pub(crate) fn start_application_processors(_platform: PlatformInfo, _apic: &LocalApic) -> bool {
    let entry = ginux_aarch64_ap_entry as *const () as usize as u64;
    for cpu in 1..2u64 {
        let ret = super::psci::cpu_on(cpu, entry, cpu);
        if ret == 0 {
            for _ in 0..2_000_000u32 {
                if AP_READY[cpu as usize].load(Ordering::Acquire) { break; }
                core::hint::spin_loop();
            }
        }
    }
    ONLINE.load(Ordering::Acquire) >= 1
}

pub(crate) fn online_count() -> usize { ONLINE.load(Ordering::Acquire) }

pub(crate) fn execute_runtime_operation(_cpu: usize, _operation: u64) -> bool { false }
pub(crate) fn begin_linux_runtime_thread(_slot: usize, _cpu: usize, _operation: u64) -> bool { false }
pub(crate) fn linux_runtime_thread_is_remote(_slot: usize) -> bool { false }
pub(crate) fn linux_runtime_thread_slot() -> Option<usize> { None }
pub(crate) fn verify_cross_cpu_mechanisms() -> bool { ONLINE.load(Ordering::Acquire) > 1 }
pub(crate) fn execute_linux_process(_cpu: usize, _root: crate::memory::FrameLease, _entry: u64, _stack: u64, _fs_base: u64, _general: [u64; 15]) -> Option<u8> { None }
pub(crate) fn begin_linux_process(_cpu: usize, _root: crate::memory::FrameLease, _entry: u64, _stack: u64, _fs_base: u64, _general: [u64; 15]) -> Option<LinuxProcessTicket> { None }
pub(crate) fn finish_linux_process(_ticket: LinuxProcessTicket) -> Option<u8> { None }
pub(crate) fn invalidate_runtime_translation(_address: u64) -> bool { false }

extern "C" { fn ginux_aarch64_ap_entry(); }
