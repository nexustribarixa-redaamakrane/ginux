//! AArch64 Linux ABI probe: file descriptors over the FAT disk (`openat`,
//! `read`, `close`), `uname`, `clock_gettime` and `getrandom`.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_OPENAT: u64 = 56;
const SYS_CLOSE: u64 = 57;
const SYS_LSEEK: u64 = 62;
const SYS_READ: u64 = 63;
const SYS_PREAD64: u64 = 67;
const SYS_PWRITE64: u64 = 68;
const SYS_READV: u64 = 65;
const SYS_WRITEV: u64 = 66;
const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_NANOSLEEP: u64 = 101;
const SYS_CLOCK_GETTIME: u64 = 113;
const SYS_CLOCK_NANOSLEEP: u64 = 115;
const SYS_UNAME: u64 = 160;
const SYS_GETRANDOM: u64 = 278;

const AT_FDCWD: u64 = (-100i64) as u64;
const O_RDONLY: u64 = 0;
const CLOCK_MONOTONIC: u64 = 1;
const TIMER_ABSTIME: u64 = 1;
const SEEK_SET: u64 = 0;
const SEEK_END: u64 = 2;
const EINVAL: u64 = (-22i64) as u64;
const EBADF: u64 = (-9i64) as u64;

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

fn elapsed_ns(first: &[u64; 2], second: &[u64; 2]) -> u64 {
    let (seconds, nanos) = if second[1] >= first[1] {
        (second[0].saturating_sub(first[0]), second[1] - first[1])
    } else {
        (
            second[0].saturating_sub(first[0]).saturating_sub(1),
            second[1] + 1_000_000_000 - first[1],
        )
    };
    seconds.saturating_mul(1_000_000_000).saturating_add(nanos)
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

    // lseek/readv on a fresh descriptor over the same FAT file.
    let fd = unsafe { syscall4(SYS_OPENAT, AT_FDCWD, path.as_ptr() as u64, O_RDONLY, 0) };
    if (fd as i64) < 0 {
        fail(b"lseek-open");
    }
    let size = unsafe { syscall3(SYS_LSEEK, fd, 0, SEEK_END) };
    if size == 0 || size > 39 {
        fail(b"lseek-end");
    }
    if unsafe { syscall3(SYS_LSEEK, fd, 0, SEEK_SET) } != 0 {
        fail(b"lseek-set");
    }
    if unsafe { syscall3(SYS_LSEEK, fd, (-1i64) as u64, SEEK_SET) } != EINVAL {
        fail(b"lseek-neg");
    }
    if unsafe { syscall3(SYS_LSEEK, 999, 0, SEEK_SET) } != EBADF {
        fail(b"lseek-badfd");
    }
    unsafe {
        syscall3(SYS_LSEEK, fd, 0, SEEK_SET);
    }

    let mut first = [0u8; 7];
    let mut second = [0u8; 32];
    let iov = [
        first.as_mut_ptr() as u64,
        first.len() as u64,
        second.as_mut_ptr() as u64,
        second.len() as u64,
    ];
    let total = unsafe { syscall3(SYS_READV, fd, iov.as_ptr() as u64, 2) };
    if total != size {
        fail(b"readv-total");
    }
    let n1 = core::cmp::min(size as usize, first.len());
    let n2 = size as usize - n1;
    let mut joined = [0u8; 39];
    joined[..n1].copy_from_slice(&first[..n1]);
    joined[n1..size as usize].copy_from_slice(&second[..n2]);
    if size < 14 || &joined[..14] != b"HELLO FROM FAT" {
        fail(b"readv-data");
    }
    write_str(b"a64-abi: lseek+readv OK\r\n");
    unsafe {
        syscall1(SYS_CLOSE, fd);
    }

    // writev emits two iovecs to the console as one logical write.
    let head = b"a64-abi: writev ";
    let tail = b"OK\r\n";
    let wiov = [
        head.as_ptr() as u64,
        head.len() as u64,
        tail.as_ptr() as u64,
        tail.len() as u64,
    ];
    let written = unsafe { syscall3(SYS_WRITEV, 1, wiov.as_ptr() as u64, 2) };
    if written != (head.len() + tail.len()) as u64 {
        fail(b"writev");
    }

    // pread64 reads at an absolute offset without moving the fd offset.
    let fd = unsafe { syscall4(SYS_OPENAT, AT_FDCWD, path.as_ptr() as u64, O_RDONLY, 0) };
    if (fd as i64) < 0 {
        fail(b"pread-open");
    }
    let mut phead = [0u8; 4];
    let mut ppeek = [0u8; 4];
    let mut ptail = [0u8; 4];
    if unsafe { syscall3(SYS_READ, fd, phead.as_mut_ptr() as u64, phead.len() as u64) } != 4 {
        fail(b"pread-read1");
    }
    if unsafe {
        syscall4(
            SYS_PREAD64,
            fd,
            ppeek.as_mut_ptr() as u64,
            ppeek.len() as u64,
            0,
        )
    } != 4
    {
        fail(b"pread64");
    }
    if unsafe { syscall3(SYS_READ, fd, ptail.as_mut_ptr() as u64, ptail.len() as u64) } != 4 {
        fail(b"pread-read2");
    }
    if &phead != b"HELL" || &ppeek != b"HELL" || &ptail != b"O FR" {
        fail(b"pread-data");
    }
    if unsafe {
        syscall4(
            SYS_PREAD64,
            fd,
            ppeek.as_mut_ptr() as u64,
            1,
            (-1i64) as u64,
        )
    } != EINVAL
    {
        fail(b"pread-neg");
    }
    unsafe {
        syscall1(SYS_CLOSE, fd);
    }
    write_str(b"a64-abi: pread64 OK\r\n");

    // pwrite64 to the console ignores the offset and emits one buffer.
    let note = b"a64-abi: pwrite OK\r\n";
    let count = unsafe {
        syscall4(
            SYS_PWRITE64,
            1,
            note.as_ptr() as u64,
            note.len() as u64,
            0,
        )
    };
    if count != note.len() as u64 {
        fail(b"pwrite64");
    }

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

    // nanosleep must actually advance the monotonic clock by ~5 ms.
    let mut before = [0u64; 2];
    unsafe {
        syscall2(SYS_CLOCK_GETTIME, CLOCK_MONOTONIC, before.as_mut_ptr() as u64);
    }
    let delay = [0u64, 5_000_000u64];
    if unsafe { syscall2(SYS_NANOSLEEP, delay.as_ptr() as u64, 0) } != 0 {
        fail(b"nanosleep");
    }
    let mut after = [0u64; 2];
    unsafe {
        syscall2(SYS_CLOCK_GETTIME, CLOCK_MONOTONIC, after.as_mut_ptr() as u64);
    }
    if elapsed_ns(&before, &after) < 4_000_000 {
        fail(b"nanosleep-time");
    }

    // clock_nanosleep relative mode advances the clock by ~1 ms.
    before = after;
    let relative = [0u64, 1_000_000u64];
    if unsafe {
        syscall4(
            SYS_CLOCK_NANOSLEEP,
            CLOCK_MONOTONIC,
            0,
            relative.as_ptr() as u64,
            0,
        )
    } != 0
    {
        fail(b"clock-nanosleep");
    }
    let mut after_relative = [0u64; 2];
    unsafe {
        syscall2(
            SYS_CLOCK_GETTIME,
            CLOCK_MONOTONIC,
            after_relative.as_mut_ptr() as u64,
        );
    }
    if elapsed_ns(&before, &after_relative) < 800_000 {
        fail(b"clock-nanosleep-time");
    }

    // A past absolute deadline returns immediately.
    let past = [0u64, 0u64];
    if unsafe {
        syscall4(
            SYS_CLOCK_NANOSLEEP,
            CLOCK_MONOTONIC,
            TIMER_ABSTIME,
            past.as_ptr() as u64,
            0,
        )
    } != 0
    {
        fail(b"clock-nanosleep-abs");
    }

    // A malformed timespec is rejected rather than spinning.
    let invalid = [0u64, 1_000_000_000u64];
    if unsafe { syscall2(SYS_NANOSLEEP, invalid.as_ptr() as u64, 0) } != EINVAL {
        fail(b"nanosleep-invalid");
    }
    write_str(b"a64-abi: sleep OK\r\n");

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
