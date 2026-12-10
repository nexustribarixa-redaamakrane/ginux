//! Architecture entry and trap helpers for native host tools.
//!
//! x86_64 uses the `int 0x80` gate with the boot record in `rbx`; AArch64
//! uses `svc #0x80` with the boot record in `x19` (the kernel selects the
//! native gate by the SVC immediate).

/// Issues a native ABI operation and returns its result.
#[cfg(target_arch = "x86_64")]
pub fn call(operation: u64, capability: u64, first: u64, second: u64) -> u64 {
    let mut result = operation;
    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") result,
            in("rdi") capability,
            in("rsi") first,
            in("rdx") second,
            options(nostack),
        );
    }
    result
}

/// Issues a native ABI operation and returns its result.
#[cfg(target_arch = "aarch64")]
pub fn call(operation: u64, capability: u64, first: u64, second: u64) -> u64 {
    let mut result = capability;
    unsafe {
        core::arch::asm!(
            "svc #0x80",
            in("x8") operation,
            inlateout("x0") capability => result,
            in("x1") first,
            in("x2") second,
            options(nostack),
        );
    }
    result
}

/// Terminates the tool through the native exit operation.
pub fn exit(status: u8) -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        unsafe {
            core::arch::asm!(
                "int 0x80",
                in("rax") crate::NATIVE_SERVICE_EXIT_OPERATION,
                in("rdi") 0_u64,
                in("rsi") u64::from(status),
                options(noreturn),
            )
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        call(crate::NATIVE_SERVICE_EXIT_OPERATION, 0, u64::from(status), 0);
        loop {
            core::hint::spin_loop();
        }
    }
}

/// Stops the tool after an unrecoverable state.
pub fn halt() -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        unsafe { core::arch::asm!("hlt", options(noreturn)) }
    }
    #[cfg(target_arch = "aarch64")]
    {
        loop {
            unsafe { core::arch::asm!("wfe", options(nomem, nostack, preserves_flags)) }
        }
    }
}

/// Faults the tool after a rejected ABI contract.
pub fn fail() -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        unsafe { core::arch::asm!("int3", options(noreturn)) }
    }
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { core::arch::asm!("brk #0", options(noreturn)) }
    }
}
