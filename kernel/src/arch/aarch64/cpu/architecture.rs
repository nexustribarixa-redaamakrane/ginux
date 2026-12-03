//! AArch64 exception/vector/CPU architecture setup.

use core::arch::global_asm;
use core::sync::atomic::{AtomicBool, Ordering};

static INSTALLED: AtomicBool = AtomicBool::new(false);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ExceptionFrame {
    pub(crate) regs: [u64; 31],
    pub(crate) sp: u64,
    pub(crate) elr: u64,
    pub(crate) spsr: u64,
    pub(crate) esr: u64,
    pub(crate) far: u64,
}

global_asm!(
    r#"
.section .text
.balign 2048
.global ginux_aarch64_vector_table
ginux_aarch64_vector_table:
// Current EL with SP0
.balign 128
    b ginux_aarch64_sync_current
.balign 128
    b ginux_aarch64_irq_current
.balign 128
    b ginux_aarch64_fiq_current
.balign 128
    b ginux_aarch64_serr_current
// Current EL with SPx
.balign 128
    b ginux_aarch64_sync_current
.balign 128
    b ginux_aarch64_irq_current
.balign 128
    b ginux_aarch64_fiq_current
.balign 128
    b ginux_aarch64_serr_current
// Lower EL AArch64
.balign 128
    b ginux_aarch64_sync_lower
.balign 128
    b ginux_aarch64_irq_lower
.balign 128
    b ginux_aarch64_fiq_lower
.balign 128
    b ginux_aarch64_serr_lower
// Lower EL AArch32
.balign 128
    b ginux_aarch64_sync_lower
.balign 128
    b ginux_aarch64_irq_lower
.balign 128
    b ginux_aarch64_fiq_lower
.balign 128
    b ginux_aarch64_serr_lower

.macro GINUX_SAVE_FRAME label handler
\label:
    sub sp, sp, #(36 * 8)
    stp x0, x1, [sp, #(0 * 16)]
    stp x2, x3, [sp, #(1 * 16)]
    stp x4, x5, [sp, #(2 * 16)]
    stp x6, x7, [sp, #(3 * 16)]
    stp x8, x9, [sp, #(4 * 16)]
    stp x10, x11, [sp, #(5 * 16)]
    stp x12, x13, [sp, #(6 * 16)]
    stp x14, x15, [sp, #(7 * 16)]
    stp x16, x17, [sp, #(8 * 16)]
    stp x18, x19, [sp, #(9 * 16)]
    stp x20, x21, [sp, #(10 * 16)]
    stp x22, x23, [sp, #(11 * 16)]
    stp x24, x25, [sp, #(12 * 16)]
    stp x26, x27, [sp, #(13 * 16)]
    stp x28, x29, [sp, #(14 * 16)]
    add x1, sp, #(36 * 8)
    stp x30, x1, [sp, #(30 * 8)]
    mrs x2, elr_el1
    mrs x3, spsr_el1
    mrs x4, esr_el1
    mrs x5, far_el1
    stp x2, x3, [sp, #(32 * 8)]
    stp x4, x5, [sp, #(34 * 8)]
    mov x0, sp
    bl \handler
    ldp x2, x3, [sp, #(32 * 8)]
    msr elr_el1, x2
    msr spsr_el1, x3
    ldp x0, x1, [sp, #(0 * 16)]
    ldp x2, x3, [sp, #(1 * 16)]
    ldp x4, x5, [sp, #(2 * 16)]
    ldp x6, x7, [sp, #(3 * 16)]
    ldp x8, x9, [sp, #(4 * 16)]
    ldp x10, x11, [sp, #(5 * 16)]
    ldp x12, x13, [sp, #(6 * 16)]
    ldp x14, x15, [sp, #(7 * 16)]
    ldp x16, x17, [sp, #(8 * 16)]
    ldp x18, x19, [sp, #(9 * 16)]
    ldp x20, x21, [sp, #(10 * 16)]
    ldp x22, x23, [sp, #(11 * 16)]
    ldp x24, x25, [sp, #(12 * 16)]
    ldp x26, x27, [sp, #(13 * 16)]
    ldp x28, x29, [sp, #(14 * 16)]
    ldr x30, [sp, #(30 * 8)]
    add sp, sp, #(36 * 8)
    eret
.endm

GINUX_SAVE_FRAME ginux_aarch64_sync_current, ginux_aarch64_exception_handler
GINUX_SAVE_FRAME ginux_aarch64_irq_current,  ginux_aarch64_irq_handler
GINUX_SAVE_FRAME ginux_aarch64_fiq_current,  ginux_aarch64_irq_handler
GINUX_SAVE_FRAME ginux_aarch64_serr_current, ginux_aarch64_exception_handler
GINUX_SAVE_FRAME ginux_aarch64_sync_lower,   ginux_aarch64_exception_handler
GINUX_SAVE_FRAME ginux_aarch64_irq_lower,    ginux_aarch64_irq_handler
GINUX_SAVE_FRAME ginux_aarch64_fiq_lower,    ginux_aarch64_irq_handler
GINUX_SAVE_FRAME ginux_aarch64_serr_lower,   ginux_aarch64_exception_handler
"#
);

extern "C" {
    static ginux_aarch64_vector_table: u8;
}

#[no_mangle]
pub extern "C" fn ginux_aarch64_exception_handler(frame: &mut ExceptionFrame) {
    let ec = (frame.esr >> 26) & 0x3f;
    // SVC from AArch64 lower EL
    if ec == 0x15 {
        crate::arch::current::cpu::linux_syscall::handle_svc(frame);
        return;
    }
    crate::serial_write("ginux: aarch64 exception esr=");
    crate::serial_write_u64(frame.esr);
    crate::serial_write(" elr=");
    crate::serial_write_u64(frame.elr);
    crate::serial_write(" far=");
    crate::serial_write_u64(frame.far);
    crate::serial_write("\r\n");
    loop {
        core::hint::spin_loop();
    }
}

#[no_mangle]
pub extern "C" fn ginux_aarch64_irq_handler(_frame: &mut ExceptionFrame) {
    let irq = crate::arch::current::gic::acknowledge();
    if irq == 1023 {
        return;
    }
    if irq == 27 {
        crate::arch::current::timer::handle_irq();
    }
    crate::arch::current::gic::end_of_interrupt(irq);
}

unsafe fn drop_to_el1_if_needed() {
    let el: u64;
    core::arch::asm!("mrs {}, CurrentEL", out(reg) el, options(nomem, nostack, preserves_flags));
    let el = (el >> 2) & 0x3;
    if el == 2 {
        // Configure EL1 to run AArch64, disable traps, set SP_EL1
        let hcr: u64 = 1u64 << 31; // RW=1
        core::arch::asm!("msr hcr_el2, {}", in(reg) hcr, options(nostack, preserves_flags));
        // SPSR_EL2: D,A,I,F masked, EL1h
        let spsr: u64 = 0x3c5;
        core::arch::asm!("msr spsr_el2, {}", in(reg) spsr, options(nostack, preserves_flags));
        let sp: u64;
        core::arch::asm!("mov {}, sp", out(reg) sp, options(nomem, nostack, preserves_flags));
        core::arch::asm!("msr sp_el1, {}", in(reg) sp, options(nostack, preserves_flags));
        let ret: u64;
        core::arch::asm!("adr {}, 1f", out(reg) ret, options(nostack, preserves_flags));
        core::arch::asm!("msr elr_el2, {}", in(reg) ret, options(nostack, preserves_flags));
        core::arch::asm!("eret", options(noreturn));
    }
    // label 1f is not reachable in Rust asm; instead do simple check-only for now.
}

pub(crate) fn current_el() -> u64 {
    let el: u64;
    unsafe { core::arch::asm!("mrs {}, CurrentEL", out(reg) el, options(nomem, nostack, preserves_flags)); }
    (el >> 2) & 0x3
}

pub(crate) fn install() -> bool {
    let el = current_el();
    if el == 2 {
        unsafe {
            let hcr: u64 = 1u64 << 31; // RW=EL1 AArch64
            core::arch::asm!("msr hcr_el2, {}", in(reg) hcr, options(nostack, preserves_flags));
            // Don't trap FP/SIMD to EL2.
            core::arch::asm!("msr cptr_el2, {}", in(reg) 0u64, options(nostack, preserves_flags));
            core::arch::asm!("isb", options(nostack, preserves_flags));
        }
    }
    unsafe {
        // Enable FP/SIMD at EL1.
        let cpacr: u64 = (3u64 << 20);
        core::arch::asm!("msr cpacr_el1, {}", in(reg) cpacr, options(nostack, preserves_flags));
        let addr = core::ptr::addr_of!(ginux_aarch64_vector_table) as u64;
        core::arch::asm!("msr vbar_el1, {}", in(reg) addr, options(nostack, preserves_flags));
        core::arch::asm!("isb", options(nostack, preserves_flags));
    }
    INSTALLED.store(true, Ordering::Release);
    true
}

pub(crate) fn installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}
