//! AArch64 Linux syscall (SVC) dispatch stub.

use super::architecture::ExceptionFrame;

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_EXIT_GROUP: u64 = 94;
const SYS_GETPID: u64 = 172;
const SYS_GETTID: u64 = 178;
const SYS_BRK: u64 = 214;
const SYS_UNAME: u64 = 160;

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
            if (fd == 1 || fd == 2) && !ptr.is_null() && len > 0 {
                let slice = unsafe { core::slice::from_raw_parts(ptr, len.min(4096)) };
                crate::serial_write_bytes(slice);
                len.min(4096) as u64
            } else {
                (-9i64) as u64 // -EBADF
            }
        }
        SYS_EXIT | SYS_EXIT_GROUP => {
            crate::serial_write("ginux: aarch64 userspace exited\r\n");
            loop { core::hint::spin_loop(); }
        }
        SYS_GETPID | SYS_GETTID => 1,
        SYS_BRK => 0,
        SYS_UNAME => (-38i64) as u64, // -ENOSYS for now
        _ => (-38i64) as u64, // -ENOSYS
    };
    frame.regs[0] = ret;
    frame.elr = frame.elr.wrapping_add(4);
}
