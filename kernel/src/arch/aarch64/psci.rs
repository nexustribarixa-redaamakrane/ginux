//! ARM PSCI calls for AArch64.

const PSCI_CPU_ON_64: u64 = 0xC400_0003;
const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;
const PSCI_SYSTEM_RESET: u64 = 0x8400_0009;

unsafe fn psci_call(fid: u64, arg0: u64, arg1: u64, arg2: u64) -> i64 {
    let ret: i64;
    // QEMU virt typically uses HVC; try HVC first.
    core::arch::asm!(
        "hvc #0",
        inlateout("x0") fid as i64 => ret,
        in("x1") arg0,
        in("x2") arg1,
        in("x3") arg2,
        options(nostack)
    );
    ret
}

pub(crate) fn cpu_on(mpidr: u64, entry: u64, context: u64) -> i64 {
    unsafe { psci_call(PSCI_CPU_ON_64, mpidr, entry, context) }
}

pub(crate) fn system_off() -> ! {
    unsafe {
        let _ = psci_call(PSCI_SYSTEM_OFF, 0, 0, 0);
    }
    loop {
        core::hint::spin_loop();
    }
}

pub(crate) fn system_reset() -> ! {
    unsafe {
        let _ = psci_call(PSCI_SYSTEM_RESET, 0, 0, 0);
    }
    loop {
        core::hint::spin_loop();
    }
}
