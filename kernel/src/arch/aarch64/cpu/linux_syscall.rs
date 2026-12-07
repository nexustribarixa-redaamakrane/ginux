//! AArch64 Linux syscall (SVC) dispatch - bring-up subset.
//!
//! Implements the syscalls required by the checked-in static user test
//! binary: `write`, `exit`/`exit_group`, `getpid`/`gettid`, `brk` and
//! anonymous `mmap`.

use super::architecture::ExceptionFrame;
use super::user_elf::{USER_HEAP_BASE, USER_HEAP_LIMIT, USER_MMAP_BASE, USER_MMAP_LIMIT};
use core::sync::atomic::{AtomicU64, Ordering};

static TEST_RETURN_ELR: AtomicU64 = AtomicU64::new(0);
static TEST_RETURN_SP: AtomicU64 = AtomicU64::new(0);

static BRK_CURRENT: AtomicU64 = AtomicU64::new(0);
static MMAP_CURRENT: AtomicU64 = AtomicU64::new(0);

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_EXIT_GROUP: u64 = 94;
const SYS_GETPID: u64 = 172;
const SYS_GETTID: u64 = 178;
const SYS_UNAME: u64 = 160;
const SYS_BRK: u64 = 214;
const SYS_MMAP: u64 = 222;

const EINVAL: u64 = (-22i64) as u64;
const ENOMEM: u64 = (-12i64) as u64;

const MAP_ANONYMOUS: u64 = 0x20;
const PAGE_SIZE: u64 = 4096;

pub(crate) fn set_test_return(elr: u64, sp: u64) {
    TEST_RETURN_SP.store(sp, Ordering::Release);
    TEST_RETURN_ELR.store(elr, Ordering::Release);
}
pub(crate) fn clear_test_return() { TEST_RETURN_ELR.store(0, Ordering::Release); }
pub(crate) fn test_return_sp_addr() -> *mut u64 { core::ptr::addr_of!(TEST_RETURN_SP) as *mut u64 }

/// Resets the per-process heap/mmap state for a fresh user image.
pub(crate) fn reset_user_memory() {
    BRK_CURRENT.store(0, Ordering::Release);
    MMAP_CURRENT.store(0, Ordering::Release);
}

fn syscall_brk(request: u64) -> u64 {
    let mut current = BRK_CURRENT.load(Ordering::Acquire);
    if current == 0 {
        current = USER_HEAP_BASE;
        BRK_CURRENT.store(current, Ordering::Release);
    }
    if request == 0 {
        return current;
    }
    if request < USER_HEAP_BASE || request > USER_HEAP_LIMIT {
        return current;
    }
    BRK_CURRENT.store(request, Ordering::Release);
    request
}

fn syscall_mmap(address: u64, length: u64, _prot: u64, flags: u64, fd: u64, _offset: u64) -> u64 {
    if address != 0 || length == 0 || (flags & MAP_ANONYMOUS) == 0 {
        return EINVAL;
    }
    if fd != u64::MAX && fd != 0 {
        return EINVAL;
    }
    let Some(length) = length.checked_add(PAGE_SIZE - 1).map(|value| value & !(PAGE_SIZE - 1)) else {
        return ENOMEM;
    };
    loop {
        let current = MMAP_CURRENT.load(Ordering::Acquire);
        let base = if current == 0 { USER_MMAP_BASE } else { current };
        let Some(end) = base.checked_add(length) else { return ENOMEM; };
        if end > USER_MMAP_LIMIT {
            return ENOMEM;
        }
        if MMAP_CURRENT
            .compare_exchange(current, end, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            unsafe { core::ptr::write_bytes(base as *mut u8, 0, length as usize); }
            return base;
        }
    }
}

pub(crate) fn handle_svc(frame: &mut ExceptionFrame) {
    let nr = frame.regs[8];
    let a0 = frame.regs[0];
    let a1 = frame.regs[1];
    let a2 = frame.regs[2];
    let a3 = frame.regs[3];
    let a4 = frame.regs[4];
    let a5 = frame.regs[5];
    let ret = match nr {
        SYS_WRITE => {
            let fd = a0;
            let ptr = a1 as *const u8;
            let len = a2 as usize;
            if (fd == 1 || fd == 2) && !ptr.is_null() && len > 0 && len <= 4096 {
                let slice = unsafe { core::slice::from_raw_parts(ptr, len) };
                crate::serial_write_bytes(slice);
                len as u64
            } else {
                (-9i64) as u64
            }
        }
        SYS_EXIT | SYS_EXIT_GROUP => {
            if crate::scheduler::aarch64_user_exit(frame, a0) {
                return;
            }
            let ret_elr = TEST_RETURN_ELR.load(Ordering::Acquire);
            if ret_elr != 0 {
                frame.elr = ret_elr;
                frame.sp = TEST_RETURN_SP.load(Ordering::Acquire);
                frame.spsr = 0x5; // EL1h
                frame.regs[0] = a0;
                TEST_RETURN_ELR.store(0, Ordering::Release);
                return;
            }
            crate::serial_write("ginux: aarch64 userspace exited\r\n");
            loop { core::hint::spin_loop(); }
        }
        crate::scheduler::A64S_THREAD_EXIT => {
            crate::scheduler::aarch64_thread_exit(frame);
            return;
        }
        SYS_GETPID | SYS_GETTID => 1,
        SYS_BRK => syscall_brk(a0),
        SYS_MMAP => syscall_mmap(a0, a1, a2, a3, a4, a5),
        SYS_UNAME => (-38i64) as u64,
        _ => (-38i64) as u64,
    };
    frame.regs[0] = ret;
    // ELR_EL1 already holds the preferred return address (the instruction
    // after SVC), so it must not be advanced again here.
}
