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
    mov x16, sp
    ldr x17, [x16, #(31 * 8)]
    mov sp, x17
    ldp x16, x17, [x16, #(8 * 16)]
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
    // SVC from AArch64. The immediate selects the ABI: `svc #0x80` is the
    // native host gate, everything else is the Linux compatibility gate.
    if ec == 0x15 {
        if frame.esr & 0xffff == crate::arch::current::cpu::native::NATIVE_SVC_IMMEDIATE {
            crate::arch::current::cpu::native::handle_svc(frame);
        } else {
            crate::arch::current::cpu::linux_syscall::handle_svc(frame);
        }
        return;
    }
    // Expected data abort (read-only page proof): skip the faulting load/store.
    if (ec == 0x25 || ec == 0x24) && crate::arch::current::paging::recover_expected_fault(frame.far)
    {
        frame.elr = frame.elr.wrapping_add(4);
        return;
    }
    crate::serial_write("ginux: aarch64 exception esr=");
    crate::serial_write_u64(frame.esr);
    crate::serial_write(" elr=");
    crate::serial_write_u64(frame.elr);
    crate::serial_write(" far=");
    crate::serial_write_u64(frame.far);
    crate::serial_write(" lr=");
    crate::serial_write_u64(frame.regs[30]);
    crate::serial_write(" sp=");
    crate::serial_write_u64(frame.sp);
    crate::serial_write("\r\n");
    loop {
        core::hint::spin_loop();
    }
}

#[no_mangle]
pub extern "C" fn ginux_aarch64_irq_handler(frame: &mut ExceptionFrame) {
    let irq = crate::arch::current::gic::acknowledge();
    if irq == 1023 {
        return;
    }
    if irq == 27 {
        crate::arch::current::timer::handle_irq();
        crate::scheduler::aarch64_timer_preempt(frame);
        crate::scheduler::aarch64_user_preempt(frame);
        crate::scheduler::aarch64_schedule(frame);
    } else if irq >= 8192 {
        // LPI delivered through the ITS translation.
        crate::arch::current::gic::record_lpi(irq);
        crate::arch::current::pci::notify_lpi(irq);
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
    unsafe {
        core::arch::asm!("mrs {}, CurrentEL", out(reg) el, options(nomem, nostack, preserves_flags));
    }
    (el >> 2) & 0x3
}

core::arch::global_asm!(
    r#"
.section .text
.global ginux_aarch64_drop_to_el1
ginux_aarch64_drop_to_el1:
    mrs x9, CurrentEL
    lsr x9, x9, #2
    and x9, x9, #3
    cmp x9, #2
    b.ne 2f
    // EL2 -> EL1: configure EL1 execution state. The kernel takes ownership
    // of EL2 (a firmware hypervisor at EL2 is displaced), so HCR_EL2 is set
    // to the minimal guest configuration with RW = AArch64 EL1.
    mov x9, #(1 << 31)          // HCR_EL2.RW = AArch64 EL1
    msr hcr_el2, x9
    msr cptr_el2, xzr           // no FP/SIMD traps to EL2
    msr hstr_el2, xzr           // no system register traps
    // Enable EL1 access to timers/counters
    mrs x9, cnthctl_el2
    orr x9, x9, #3              // EL1PCTEN, EL1PCEN
    msr cnthctl_el2, x9
    msr cntvoff_el2, xzr
    // Inherit the EL2 address space so EL1 runs with the MMU on: with the
    // MMU off all memory is Device-nGnRnE and unaligned accesses fault.
    mrs x9, sctlr_el2
    msr sctlr_el1, x9
    mrs x9, ttbr0_el2
    msr ttbr0_el1, x9
    msr ttbr1_el1, x9
    mrs x9, tcr_el2
    and x9, x9, #0xffffffff     // EL2's T0 fields; add a sane T1 config
    orr x9, x9, #(16 << 16)
    msr tcr_el1, x9
    mrs x9, mair_el2
    msr mair_el1, x9
    mrs x9, vbar_el2
    msr vbar_el1, x9
    // SPSR_EL2: EL1h with DAIF masked
    mov x9, #0x3c5
    msr spsr_el2, x9
    // SP_EL1 = current SP
    mov x9, sp
    msr sp_el1, x9
    adr x9, 1f
    msr elr_el2, x9
    isb
    eret
1:
    // Now at EL1
2:
    ret
"#
);

core::arch::global_asm!(
    r#"
.section .text
.global ginux_aarch64_enter_el0
// x0 = entry, x1 = user_sp, x2 = test_return_sp_addr, x3 = spsr,
// x4 = native boot record (placed in x19 for the tool entry stub)
ginux_aarch64_enter_el0:
    // Save callee-saved regs and kernel return info
    sub sp, sp, #96
    stp x19, x20, [sp, #0]
    stp x21, x22, [sp, #16]
    stp x23, x24, [sp, #32]
    stp x25, x26, [sp, #48]
    stp x27, x28, [sp, #64]
    stp x29, x30, [sp, #80]
    mov x19, sp
    str x19, [x2]            // store kernel sp for SVC exit return
    // Set up EL0
    msr sp_el0, x1
    msr elr_el1, x0
    msr spsr_el1, x3
    mov x19, x4
    mov x0, xzr
    mov x1, xzr
    mov x2, xzr
    mov x3, xzr
    mov x4, xzr
    mov x5, xzr
    mov x6, xzr
    mov x7, xzr
    mov x8, xzr
    mov x9, xzr
    mov x10, xzr
    mov x11, xzr
    mov x12, xzr
    mov x13, xzr
    mov x14, xzr
    mov x15, xzr
    mov x16, xzr
    mov x17, xzr
    mov x18, xzr
    mov x20, xzr
    mov x21, xzr
    mov x22, xzr
    mov x23, xzr
    mov x24, xzr
    mov x25, xzr
    mov x26, xzr
    mov x27, xzr
    mov x28, xzr
    mov x29, xzr
    mov x30, xzr
    eret
.global ginux_aarch64_enter_el0_frame
// x0 = saved EL0 ExceptionFrame, x1 = user sp (SP_EL0), x2 = return sp slot
ginux_aarch64_enter_el0_frame:
    sub sp, sp, #96
    stp x19, x20, [sp, #0]
    stp x21, x22, [sp, #16]
    stp x23, x24, [sp, #32]
    stp x25, x26, [sp, #48]
    stp x27, x28, [sp, #64]
    stp x29, x30, [sp, #80]
    mov x19, sp
    str x19, [x2]
    msr sp_el0, x1
    mov x13, x0
    ldr x14, [x13, #(32 * 8)]
    ldr x15, [x13, #(33 * 8)]
    msr elr_el1, x14
    msr spsr_el1, x15
    ldp x0, x1, [x13, #0]
    ldp x2, x3, [x13, #16]
    ldp x4, x5, [x13, #32]
    ldp x6, x7, [x13, #48]
    ldp x8, x9, [x13, #64]
    ldp x10, x11, [x13, #80]
    ldr x12, [x13, #(12 * 8)]
    ldr x14, [x13, #(14 * 8)]
    ldr x15, [x13, #(15 * 8)]
    ldr x16, [x13, #(16 * 8)]
    ldr x17, [x13, #(17 * 8)]
    ldr x18, [x13, #(18 * 8)]
    ldp x19, x20, [x13, #(19 * 8)]
    ldp x21, x22, [x13, #(21 * 8)]
    ldp x23, x24, [x13, #(23 * 8)]
    ldp x25, x26, [x13, #(25 * 8)]
    ldp x27, x28, [x13, #(27 * 8)]
    ldp x29, x30, [x13, #(29 * 8)]
    ldr x13, [x13, #(13 * 8)]
    eret
.global ginux_aarch64_user_test_return
ginux_aarch64_user_test_return:
    // Returned from SVC exit; x0 has exit code
    ldp x19, x20, [sp, #0]
    ldp x21, x22, [sp, #16]
    ldp x23, x24, [sp, #32]
    ldp x25, x26, [sp, #48]
    ldp x27, x28, [sp, #64]
    ldp x29, x30, [sp, #80]
    add sp, sp, #96
    ret
"#
);

extern "C" {
    fn ginux_aarch64_drop_to_el1();
    fn ginux_aarch64_enter_el0(
        entry: u64,
        user_sp: u64,
        test_return_sp_slot: *mut u64,
        spsr: u64,
        boot_record: u64,
    ) -> u64;
    fn ginux_aarch64_user_test_return();
    fn ginux_aarch64_enter_el0_frame(
        frame: *const ExceptionFrame,
        user_sp: u64,
        test_return_sp_slot: *mut u64,
    ) -> u64;
}

/// Resumes a saved EL0 frame (used by the nested spawn runner).
pub(crate) fn enter_el0_frame(frame: &ExceptionFrame, user_sp: u64) -> u64 {
    let sp_slot = crate::arch::current::cpu::linux_syscall::test_return_sp_addr();
    unsafe { ginux_aarch64_enter_el0_frame(frame, user_sp, sp_slot) }
}

/// Runs `entry` at EL0 with IRQs masked and returns its exit code.
pub(crate) fn enter_el0_test(entry: u64, user_sp: u64) -> u64 {
    enter_el0_with_spsr(entry, user_sp, 0x3c0)
}

/// Runs `entry` at EL0 with IRQs enabled so the timer can preempt it.
pub(crate) fn enter_el0_preemptable(entry: u64, user_sp: u64) -> u64 {
    enter_el0_with_spsr(entry, user_sp, 0x0)
}

fn enter_el0_with_spsr(entry: u64, user_sp: u64, spsr: u64) -> u64 {
    enter_el0_with_record(entry, user_sp, spsr, 0)
}

/// Enters EL0 with the native boot record in x19 (native ABI tools read it
/// in their entry stub).
pub(crate) fn enter_el0_native(entry: u64, user_sp: u64, boot_record: u64) -> u64 {
    enter_el0_with_record(entry, user_sp, 0x3c0, boot_record)
}

fn enter_el0_with_record(entry: u64, user_sp: u64, spsr: u64, boot_record: u64) -> u64 {
    let ret_addr = ginux_aarch64_user_test_return as *const () as usize as u64;
    let sp_slot = crate::arch::current::cpu::linux_syscall::test_return_sp_addr();
    crate::arch::current::cpu::linux_syscall::set_test_return(ret_addr, 0);
    let ret = unsafe { ginux_aarch64_enter_el0(entry, user_sp, sp_slot, spsr, boot_record) };
    crate::arch::current::cpu::linux_syscall::clear_test_return();
    ret
}

static BOOT_EL: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// The exception level the kernel was entered at (2 means a hypervisor
/// firmware occupied EL2, which also owns the PSCI conduit).
pub(crate) fn boot_el() -> u64 {
    BOOT_EL.load(Ordering::Acquire)
}

pub(crate) fn install() -> bool {
    BOOT_EL.store(current_el(), Ordering::Release);
    unsafe {
        ginux_aarch64_drop_to_el1();
    }
    unsafe {
        let cpacr: u64 = 3u64 << 20;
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
