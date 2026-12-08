//! AArch64 Linux ABI probe: file descriptors over the FAT disk (`openat`,
//! `read`, `close`), `uname`, `clock_gettime` and `getrandom`.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_OPENAT: u64 = 56;
const SYS_CLOSE: u64 = 57;
const SYS_READ: u64 = 63;
const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_CLOCK_GETTIME: u64 = 113;
const SYS_UNAME: u64 = 160;
const SYS_GETRANDOM: u64 = 278;

const AT_FDCWD: u64 = (-100i64) as u64;
const O_RDONLY: u64 = 0;
const CLOCK_MONOTONIC: u64 = 1;

#[inline(always)]
unsafe fn syscall1(nr: u64, a0: u64) -> u64 {
    let ret: u64;
    core::arch::asm!("svc #0", in("x8") nr, inlateout("x0") a0 => ret, options(nostack));
    ret
}

#[inline(always)]
unsafe fn syscall2(nr: u64, a0: u64, a1: u64) -> u64 {
    let ret: u64;
    core::arch::asm!("svc #0", in("x8") nr, inlateout("x0") a0 => ret, in("x1") a1, options(nostack));
    ret
}

#[inline(always)]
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

#[inline(always)]
unsafe fn syscall4(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
    let ret: u64;
    core::arch::asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") a0 => ret,
        in("x1") a1,
        in("x2") a2,
        in("x3") a3,
        options(nostack),
    );
    ret
}

fn write_str(s: &[u8]) {
    unsafe {
        syscall3(SYS_WRITE, 1, s.as_ptr() as u64, s.len() as u64);
    }
}

fn exit(code: u64) -> ! {
    unsafe {
        syscall1(SYS_EXIT, code);
    }
    loop {
        core::hint::spin_loop();
    }
}

fn fail(reason: &[u8]) -> ! {
    write_str(b"a64-abi: FAIL ");
    write_str(reason);
    write_str(b"\r\n");
    exit(1)
}

fn c_string_length(buffer: &[u8]) -> usize {
    buffer.iter().position(|byte| *byte == 0).unwrap_or(buffer.len())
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
    write_str(b"a64-abi: start\r\n");

    // openat/read/close against the FAT disk.
    let path = b"HELLO.TXT\0";
    let fd = unsafe { syscall4(SYS_OPENAT, AT_FDCWD, path.as_ptr() as u64, O_RDONLY, 0) };
    if (fd as i64) < 0 {
        fail(b"open");
    }
    let mut data = [0u8; 128];
    let count = unsafe { syscall3(SYS_READ, fd, data.as_mut_ptr() as u64, data.len() as u64) };
    unsafe {
        syscall1(SYS_CLOSE, fd);
    }
    if (count as i64) <= 0 {
        fail(b"read");
    }
    write_str(b"a64-abi: file ");
    write_str(&data[..count as usize]);

    // uname.
    let mut uts = [0u8; 65 * 6];
    if unsafe { syscall1(SYS_UNAME, uts.as_mut_ptr() as u64) } != 0 {
        fail(b"uname");
    }
    let sysname = &uts[..c_string_length(&uts[..65])];
    write_str(b"a64-abi: uname ");
    write_str(sysname);
    write_str(b"\r\n");

    // clock_gettime must be monotonic and nanosecond-bounded.
    let mut first = [0u64; 2];
    if unsafe { syscall2(SYS_CLOCK_GETTIME, CLOCK_MONOTONIC, first.as_mut_ptr() as u64) } != 0
        || first[1] >= 1_000_000_000
    {
        fail(b"clock");
    }
    let mut second = [0u64; 2];
    if unsafe { syscall2(SYS_CLOCK_GETTIME, CLOCK_MONOTONIC, second.as_mut_ptr() as u64) } != 0
        || second[1] >= 1_000_000_000
        || (second[0], second[1]) < (first[0], first[1])
    {
        fail(b"clock-order");
    }
    write_str(b"a64-abi: clock OK\r\n");

    // getrandom must fill the buffer with non-zero bytes.
    let mut random = [0u8; 16];
    let filled = unsafe { syscall3(SYS_GETRANDOM, random.as_mut_ptr() as u64, 16, 0) };
    if filled != 16 || random.iter().all(|byte| *byte == 0) {
        fail(b"getrandom");
    }
    write_str(b"a64-abi: random OK\r\n");

    write_str(b"a64-abi: exit 0\r\n");
    exit(0)
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    write_str(b"a64-abi: panic\r\n");
    exit(101)
}
