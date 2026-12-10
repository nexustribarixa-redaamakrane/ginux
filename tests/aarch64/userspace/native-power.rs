//! Host power-control probe: requests DOMAIN_HOST_SHUTDOWN through the
//! `/dev/ginuxctl` ioctl. A successful request powers QEMU off, so reaching
//! the trailing print means the operation was rejected.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_IOCTL: u64 = 29;
const GINUX_CONTROL_IOCTL: u64 = 0xc020_4701;

#[repr(C)]
struct ControlRequest {
    size: u32,
    version: u16,
    reserved: u16,
    operation: u64,
    first: u64,
    second: u64,
}

const DOMAIN_CONTROL_OPERATION: u64 = 33;
const DOMAIN_HOST_SHUTDOWN: u64 = 4;

unsafe fn syscall3(nr: u64, a0: u64, a1: u64, a2: u64) -> u64 {
    let ret: u64;
    core::arch::asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") a0 => ret,
        in("x1") a1,
        in("x2") a2,
        options(nostack),
    );
    ret
}

fn write_str(s: &[u8]) {
    unsafe {
        syscall3(SYS_WRITE, 1, s.as_ptr() as u64, s.len() as u64);
    }
}

fn write_decimal(mut value: u64) {
    let mut digits = [0u8; 20];
    let mut count = 0;
    if value == 0 {
        digits[0] = b'0';
        count = 1;
    }
    while value != 0 {
        digits[count] = b'0' + (value % 10) as u8;
        value /= 10;
        count += 1;
    }
    let mut out = [0u8; 20];
    for index in 0..count {
        out[index] = digits[count - 1 - index];
    }
    write_str(&out[..count]);
}

fn exit(code: u64) -> ! {
    unsafe {
        syscall3(SYS_EXIT, code, 0, 0);
    }
    loop {
        core::hint::spin_loop();
    }
}

global_asm!(
    r#"
.section .text._start
.global _start
_start:
    mov x0, sp
    bl ginux_user_main
1:  b 1b
"#
);

#[no_mangle]
extern "C" fn ginux_user_main(_sp: u64) -> ! {
    write_str(b"a64-power: requesting shutdown\r\n");
    let request = ControlRequest {
        size: 32,
        version: 0,
        reserved: 0,
        operation: DOMAIN_CONTROL_OPERATION,
        first: DOMAIN_HOST_SHUTDOWN,
        second: 0,
    };
    let result = unsafe {
        syscall3(
            SYS_IOCTL,
            3,
            GINUX_CONTROL_IOCTL,
            &request as *const ControlRequest as u64,
        )
    };
    write_str(b"a64-power: shutdown returned=");
    write_decimal(result);
    write_str(b"\r\n");
    exit(2)
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    exit(1)
}
