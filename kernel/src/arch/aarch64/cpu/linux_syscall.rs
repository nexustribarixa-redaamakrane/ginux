//! AArch64 Linux syscall (SVC) dispatch - minimal bring-up.

use super::architecture::ExceptionFrame;
use core::sync::atomic::{AtomicU64, Ordering};

static TEST_RETURN_ELR: AtomicU64 = AtomicU64::new(0);
static TEST_RETURN_SP: AtomicU64 = AtomicU64::new(0);

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_EXIT_GROUP: u64 = 94;
const SYS_GETPID: u64 = 172;
const SYS_GETTID: u64 = 178;
const SYS_BRK: u64 = 214;
const SYS_UNAME: u64 = 160;

pub(crate) fn set_test_return(elr: u64, sp: u64) {
    TEST_RETURN_SP.store(sp, Ordering::Release);
    TEST_RETURN_ELR.store(elr, Ordering::Release);
}
pub(crate) fn clear_test_return() { TEST_RETURN_ELR.store(0, Ordering::Release); }
pub(crate) fn test_return_sp_addr() -> *mut u64 { core::ptr::addr_of!(TEST_RETURN_SP) as *mut u64 }

pub(crate) fn handle_svc(frame: &mut ExceptionFrame) {
    let nr = frame.regs[8];
    let a0 = frame.regs[0];
    let a1 = frame.regs[1];
    let a2 = frame.regs[2];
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
        SYS_GETPID | SYS_GETTID => 1,
        SYS_BRK => 0,
        SYS_UNAME => (-38i64) as u64,
        _ => (-38i64) as u64,
    };
    frame.regs[0] = ret;
    frame.elr = frame.elr.wrapping_add(4);
}
