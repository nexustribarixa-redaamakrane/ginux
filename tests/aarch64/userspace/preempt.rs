//! Two-thread EL0 preemption probe.
//!
//! The kernel starts two threads of this same static ELF64 image with
//! different stacks and argv[1] = "0" / "1". Each thread increments its own
//! shared counter and records whether it ever observed the other thread's
//! counter advance while it was still looping - which can only happen if the
//! timer IRQ preempted one thread for the other. Exit status 0 means the
//! thread observed the other one; 1 means it did not (no preemption).

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;

const TARGET_ITERATIONS: u64 = 200_000_000;

static mut COUNTERS: [u64; 2] = [0; 2];
static mut SAW_OTHER: [u64; 2] = [0; 2];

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

fn write_str(s: &[u8]) {
    unsafe {
        syscall3(SYS_WRITE, 1, s.as_ptr() as u64, s.len() as u64);
    }
}

/// Builds one line in a buffer so a single write syscall keeps it atomic
/// even while the other thread is printing.
struct Line {
    buffer: [u8; 96],
    length: usize,
}

impl Line {
    fn new() -> Self {
        Self { buffer: [0; 96], length: 0 }
    }

    fn text(&mut self, text: &[u8]) {
        let count = text.len().min(self.buffer.len() - self.length);
        self.buffer[self.length..self.length + count].copy_from_slice(&text[..count]);
        self.length += count;
    }

    fn number(&mut self, mut value: u64) {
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
        for index in (0..count).rev() {
            self.text(&digits[index..index + 1]);
        }
    }

    fn write(&self) {
        write_str(&self.buffer[..self.length]);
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
    let argc = unsafe { core::ptr::read_volatile(sp as *const u64) };
    let argv = (sp + 8) as *const u64;
    let mut id = 0usize;
    if argc >= 2 {
        let argument = unsafe { core::ptr::read_volatile(argv.add(1)) } as *const u8;
        id = (unsafe { core::ptr::read_volatile(argument) }.wrapping_sub(b'0') as usize) & 1;
    }
    let other = 1 - id;

    let counters = core::ptr::addr_of_mut!(COUNTERS) as *mut u64;
    let saw = core::ptr::addr_of_mut!(SAW_OTHER) as *mut u64;
    // Run until the other thread has demonstrably made progress, so a pass
    // requires real interleaving rather than a lucky short workload. The
    // bound only exists to keep a non-preempting kernel from hanging.
    let mut iteration = 0u64;
    while unsafe { core::ptr::read_volatile(saw.add(id)) } == 0 && iteration < TARGET_ITERATIONS {
        unsafe {
            let own = core::ptr::read_volatile(counters.add(id));
            core::ptr::write_volatile(counters.add(id), own + 1);
            if core::ptr::read_volatile(counters.add(other)) > 0 {
                core::ptr::write_volatile(saw.add(id), 1);
            }
        }
        iteration += 1;
    }

    let observed = unsafe { core::ptr::read_volatile(saw.add(id)) };
    let own = unsafe { core::ptr::read_volatile(counters.add(id)) };
    let mut line = Line::new();
    line.text(b"a64-preempt: thread ");
    line.number(id as u64);
    line.text(b" done counter=");
    line.number(own);
    line.text(b" saw_other=");
    line.number(observed);
    line.text(b"\r\n");
    line.write();
    exit(if observed != 0 { 0 } else { 1 })
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    write_str(b"a64-preempt: panic\r\n");
    exit(101)
}
