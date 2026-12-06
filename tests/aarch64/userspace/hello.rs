//! Minimal static AArch64 Linux-ABI user program used by the QEMU smoke tests.
//!
//! It is built as a freestanding ELF64 binary and loaded by the Ginux AArch64
//! ELF loader. It exercises the startup stack (argc/argv/envp), `write`,
//! `brk`, `mmap` and `exit`, and prints markers the smoke test asserts on.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_BRK: u64 = 214;
const SYS_MMAP: u64 = 222;

const MAP_PRIVATE: u64 = 0x02;
const MAP_ANONYMOUS: u64 = 0x20;
const PROT_READ_WRITE: u64 = 0x3;

#[inline(always)]
unsafe fn syscall1(nr: u64, a0: u64) -> u64 {
    let ret: u64;
    core::arch::asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") a0 => ret,
        options(nostack),
    );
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
unsafe fn syscall6(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
    let ret: u64;
    core::arch::asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") a0 => ret,
        in("x1") a1,
        in("x2") a2,
        in("x3") a3,
        in("x4") a4,
        in("x5") a5,
        options(nostack),
    );
    ret
}

fn write_str(s: &[u8]) {
    unsafe {
        syscall3(SYS_WRITE, 1, s.as_ptr() as u64, s.len() as u64);
    }
}

fn write_hex(mut value: u64) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    write_str(b"0x");
    let mut digits = [0u8; 16];
    let mut count = 0;
    if value == 0 {
        write_str(b"0");
        return;
    }
    while value != 0 && count < 16 {
        digits[count] = HEX[(value & 0xf) as usize];
        value >>= 4;
        count += 1;
    }
    let mut out = [0u8; 16];
    for i in 0..count {
        out[i] = digits[count - 1 - i];
    }
    write_str(&out[..count]);
}

fn exit(code: u64) -> ! {
    unsafe {
        syscall1(SYS_EXIT, code);
    }
    loop {
        core::hint::spin_loop();
    }
}

/// Entry shim: Rust's `_start` prologue could move `sp` before we read it, so
/// capture the initial stack pointer in an assembly trampoline first.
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
extern "C" fn ginux_user_main(sp: u64) -> ! {
    // Linux AArch64 process startup stack:
    //   argc, argv[argc], NULL, envp[], NULL, auxv...
    let argc = unsafe { core::ptr::read_volatile(sp as *const u64) };
    let argv = (sp + 8) as *const u64;
    let envp = unsafe { argv.add(argc as usize + 1) };

    write_str(b"a64-user: start argc=");
    write_hex(argc);
    write_str(b"\r\n");

    if argc >= 2 {
        let arg1 = unsafe { core::ptr::read_volatile(argv.add(1)) } as *const u8;
        let mut len = 0usize;
        while unsafe { core::ptr::read_volatile(arg1.add(len)) } != 0 {
            len += 1;
        }
        let bytes = unsafe { core::slice::from_raw_parts(arg1, len) };
        write_str(b"a64-user: argv1=");
        write_str(bytes);
        write_str(b"\r\n");
    }

    let env0 = unsafe { core::ptr::read_volatile(envp) } as *const u8;
    if !env0.is_null() {
        let mut len = 0usize;
        while unsafe { core::ptr::read_volatile(env0.add(len)) } != 0 {
            len += 1;
        }
        let bytes = unsafe { core::slice::from_raw_parts(env0, len) };
        write_str(b"a64-user: env0=");
        write_str(bytes);
        write_str(b"\r\n");
    }

    // brk: query, extend by one page, prove the new page is writable.
    let current = unsafe { syscall1(SYS_BRK, 0) };
    let extended = unsafe { syscall1(SYS_BRK, current + 4096) };
    if current == 0 || extended != current + 4096 {
        write_str(b"a64-user: brk FAIL\r\n");
        exit(1);
    }
    unsafe {
        let last = (extended - 1) as *mut u8;
        core::ptr::write_volatile(last, 0x5a);
        if core::ptr::read_volatile(last as *const u8) != 0x5a {
            write_str(b"a64-user: brk readback FAIL\r\n");
            exit(1);
        }
    }
    write_str(b"a64-user: brk OK base=");
    write_hex(current);
    write_str(b"\r\n");

    // mmap: anonymous private page, prove it is zeroed and writable.
    let mapped = unsafe {
        syscall6(
            SYS_MMAP,
            0,
            4096,
            PROT_READ_WRITE,
            MAP_PRIVATE | MAP_ANONYMOUS,
            u64::MAX,
            0,
        )
    };
    if mapped == 0 || mapped == u64::MAX {
        write_str(b"a64-user: mmap FAIL\r\n");
        exit(1);
    }
    unsafe {
        if core::ptr::read_volatile(mapped as *const u64) != 0 {
            write_str(b"a64-user: mmap not zero FAIL\r\n");
            exit(1);
        }
        core::ptr::write_volatile(mapped as *mut u64, 0x1122_3344_5566_7788);
        if core::ptr::read_volatile(mapped as *const u64) != 0x1122_3344_5566_7788 {
            write_str(b"a64-user: mmap readback FAIL\r\n");
            exit(1);
        }
    }
    write_str(b"a64-user: mmap OK at=");
    write_hex(mapped);
    write_str(b"\r\n");

    write_str(b"a64-user: exit 0\r\n");
    exit(0)
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    write_str(b"a64-user: panic\r\n");
    exit(101)
}
